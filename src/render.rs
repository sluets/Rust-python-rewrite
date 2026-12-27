//! One GL context and atlas for every surface. The platform makes the context
//! current before construction and each draw. Context destruction frees GPU objects.
use crate::{config::Color, egl, layout::Rect, widgets::Paint};
use cosmic_text::{
    Attrs, Buffer, CacheKey, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
};
use glow::{self as gl, HasContext};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
};
type LabelKey = (String, String, u32, bool);
const SIDE: i32 = 1024;
#[derive(Clone, Copy)]
struct Glyph {
    uv: Rect,
    left: i32,
    top: i32,
    kind: f32,
}
use crate::images::{Loader, MAX_TEXTURES, Pixels};
#[derive(Clone, Copy)]
struct Texture {
    handle: gl::Texture,
    aspect: f32,
    tone_range: [f32; 2],
}
pub struct Renderer {
    glyph_texture: gl::Texture,
    profile_glyphs: bool,
    textures: HashMap<String, (Option<Texture>, u64)>,
    texture_limit: usize,
    preload: Option<VecDeque<String>>,
    notification_key: Option<String>,
    tick: u64,
    loader: Option<Loader>,
    image_worker_failed: bool,
    ready: Vec<(String, Option<Pixels>)>,
    pub waiting: bool,
    pub calls: usize,
    gl: gl::Context,
    fonts: FontSystem,
    raster: SwashCache,
    labels: HashMap<LabelKey, (Rc<Buffer>, u64)>,
    screen: gl::UniformLocation,
    atlas: HashMap<CacheKey, Glyph>,
    x: i32,
    y: i32,
    row: i32,
    vertices: Vec<f32>,
    clip: Option<Rect>,
    corners: [Option<f32>; 4],
}
impl Renderer {
    pub fn load_editor_fonts(&self, editor: &mut crate::editor::ThemeEditor) {
        editor.load_fonts(&self.fonts)
    }
    #[cfg(test)]
    pub fn new(software: bool) -> Result<Self, String> {
        Self::with_fonts(software, None)
    }
    pub fn with_fonts(
        software: bool,
        fonts: Option<std::thread::JoinHandle<FontSystem>>,
    ) -> Result<Self, String> {
        unsafe {
            // glow's constructor panics if a driver cannot expose a valid GL
            // version. Convert that library initialization failure to a diagnostic.
            let (g, name, version) = std::panic::catch_unwind(|| {
                let g = gl::Context::from_loader_function(egl::load);
                let name = g.get_parameter_string(gl::RENDERER);
                let version = g.get_parameter_string(gl::VERSION);
                (g, name, version)
            })
            .map_err(|_| {
                "Could not initialize GLES entry points or read driver information".to_owned()
            })?;
            eprintln!("{name} / {version}");
            if !version.contains("OpenGL ES 3") {
                return Err("GLES 3 required".into());
            }
            if [
                "llvmpipe",
                "softpipe",
                "swrast",
                "swiftshader",
                "software rasterizer",
            ]
            .iter()
            .any(|s| name.to_lowercase().contains(s))
            {
                if !software {
                    return Err(
                        "software renderer refused (use --allow-software for diagnostics)".into(),
                    );
                }
                eprintln!("Diagnostic software rendering enabled");
            }
            let program = g
                .create_program()
                .map_err(|error| format!("Create GL program: {error}"))?;
            for (kind, src) in [
                (gl::VERTEX_SHADER, include_str!("vertex.glsl")),
                (gl::FRAGMENT_SHADER, include_str!("fragment.glsl")),
            ] {
                let shader = g
                    .create_shader(kind)
                    .map_err(|error| format!("Create GL shader: {error}"))?;
                g.shader_source(shader, src);
                g.compile_shader(shader);
                if !g.get_shader_compile_status(shader) {
                    return Err(format!(
                        "Compile GL shader: {}",
                        g.get_shader_info_log(shader)
                    ));
                }
                g.attach_shader(program, shader);
                g.delete_shader(shader);
            }
            g.link_program(program);
            if !g.get_program_link_status(program) {
                return Err(format!(
                    "Link GL program: {}",
                    g.get_program_info_log(program)
                ));
            }
            g.use_program(Some(program));
            g.bind_vertex_array(Some(
                g.create_vertex_array()
                    .map_err(|error| format!("Create GL vertex array: {error}"))?,
            ));
            g.bind_buffer(
                gl::ARRAY_BUFFER,
                Some(
                    g.create_buffer()
                        .map_err(|error| format!("Create GL buffer: {error}"))?,
                ),
            );
            for i in 0..7 {
                g.enable_vertex_attrib_array(i);
                g.vertex_attrib_pointer_f32(i, 4, gl::FLOAT, false, 112, i as i32 * 16)
            }
            let glyph_texture = g
                .create_texture()
                .map_err(|error| format!("Create GL glyph texture: {error}"))?;
            g.bind_texture(gl::TEXTURE_2D, Some(glyph_texture));
            g.tex_storage_2d(gl::TEXTURE_2D, 1, gl::RGBA8, SIDE, SIDE);
            for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32)
            }
            g.enable(gl::BLEND);
            g.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            let screen = g
                .get_uniform_location(program, "screen")
                .ok_or("Missing GL screen uniform")?;
            let error = g.get_error();
            if error != gl::NO_ERROR {
                return Err(format!("Initialize GL renderer failed (GL 0x{error:04x})"));
            }
            crate::startup::stage("renderer_init");
            let fonts = if let Some(worker) = fonts {
                let fonts = worker.join().map_err(|_| "Font discovery worker failed")?;
                crate::startup::stage("font_wait");
                fonts
            } else {
                FontSystem::new()
            };
            Ok(Self {
                glyph_texture,
                profile_glyphs: crate::startup::enabled(),
                textures: HashMap::new(),
                texture_limit: MAX_TEXTURES,
                preload: None,
                notification_key: None,
                tick: 0,
                loader: None,
                image_worker_failed: false,
                ready: Vec::new(),
                waiting: false,
                calls: 0,
                labels: HashMap::new(),
                screen,
                gl: g,
                fonts,
                raster: SwashCache::new(),
                atlas: HashMap::new(),
                x: 0,
                y: 0,
                row: 0,
                vertices: vec![],
                clip: None,
                corners: [None; 4],
            })
        }
    }
    fn flush(&mut self) {
        if self.vertices.is_empty() {
            return;
        }
        self.calls += 1;
        // Only initialized contiguous f32 data is exposed for the synchronous upload.
        unsafe {
            let bytes =
                std::slice::from_raw_parts(self.vertices.as_ptr().cast(), self.vertices.len() * 4);
            self.gl
                .buffer_data_u8_slice(gl::ARRAY_BUFFER, bytes, gl::STREAM_DRAW);
            self.gl
                .draw_arrays(gl::TRIANGLES, 0, (self.vertices.len() / 28) as i32);
        }
        self.vertices.clear()
    }
    fn glyph(&mut self, key: CacheKey) -> Option<Glyph> {
        if let Some(g) = self.atlas.get(&key) {
            return Some(*g);
        }
        let image = self.raster.get_image_uncached(&mut self.fonts, key)?;
        let p = image.placement;
        let (w, h) = (p.width as i32, p.height as i32);
        if w == 0 || h == 0 || w > SIDE || h > SIDE {
            return None;
        }
        if self.x + w > SIDE {
            self.x = 0;
            self.y += self.row;
            self.row = 0
        }
        if self.y + h > SIDE {
            // Submit old coordinates before reusing the texture storage.
            self.flush();
            self.atlas.clear();
            self.x = 0;
            self.y = 0;
            self.row = 0;
        }
        let (kind, data) = match image.content {
            SwashContent::Mask => (
                1.,
                image
                    .data
                    .into_iter()
                    .flat_map(|a| [255, 255, 255, a])
                    .collect(),
            ),
            SwashContent::Color => (2., image.data),
            _ => return None,
        };
        assert_eq!(data.len(), (w * h * 4) as usize);
        unsafe {
            self.gl.tex_sub_image_2d(
                gl::TEXTURE_2D,
                0,
                self.x,
                self.y,
                w,
                h,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelUnpackData::Slice(Some(&data)),
            )
        }
        let glyph = Glyph {
            uv: Rect(self.x as f32, self.y as f32, w as f32, h as f32),
            left: p.left,
            top: p.top,
            kind,
        };
        self.x += w;
        self.row = self.row.max(h);
        self.atlas.insert(key, glyph);
        Some(glyph)
    }
    fn quad(&mut self, r: Rect, uv: Rect, style: Color, colors: [Color; 3]) {
        // Crop geometry while retaining original bounds and texture coordinates.
        // This preserves gradients and avoids splitting the current GPU batch.
        let c = self.clip.map_or(r, |clip| r.intersect(clip));
        if c.2 <= 0. || c.3 <= 0. {
            return;
        }
        let radii = self.corners.map(|value| value.unwrap_or(style[0]));
        for (u, v) in [(0., 0.), (1., 0.), (0., 1.), (0., 1.), (1., 0.), (1., 1.)] {
            let x = c.0 + c.2 * u;
            let y = c.1 + c.3 * v;
            let (u, v) = if c == r {
                (u, v)
            } else {
                ((x - r.0) / r.2, (y - r.1) / r.3)
            };
            self.vertices.extend([
                x,
                y,
                (uv.0 + u * uv.2) / SIDE as f32,
                (uv.1 + v * uv.3) / SIDE as f32,
                r.0,
                r.1,
                r.2,
                r.3,
            ]);
            self.vertices.extend(style);
            for c in colors {
                self.vertices.extend(c)
            }
            self.vertices.extend(radii);
        }
    }
    fn shape(&mut self, text: &str, size: f32, font: &str, bold: bool) -> Rc<Buffer> {
        let line = size * 1.25;
        // Position and tint can change without reshaping a label.
        let key = (font.to_owned(), text.to_owned(), size.to_bits(), bold);
        self.tick += 1;
        if let Some((buffer, age)) = self.labels.get_mut(&key) {
            *age = self.tick;
            return buffer.clone();
        }
        if self.labels.len() >= 128 {
            let oldest = self
                .labels
                .iter()
                .min_by_key(|(_, (_, age))| *age)
                .unwrap()
                .0
                .clone();
            self.labels.remove(&oldest);
        }
        self.labels
            .entry(key)
            .or_insert_with(|| {
                let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, line));
                buffer.set_size(&mut self.fonts, None, Some(line));
                buffer.set_text(
                    &mut self.fonts,
                    text,
                    &Attrs::new().family(Family::Name(font)).weight(if bold {
                        cosmic_text::Weight::BOLD
                    } else {
                        cosmic_text::Weight::NORMAL
                    }),
                    Shaping::Advanced,
                );
                buffer.shape_until_scroll(&mut self.fonts, false);
                (Rc::new(buffer), self.tick)
            })
            .0
            .clone()
    }
    pub fn measure(&mut self, text: &str, size: f32, font: &str, bold: bool) -> f32 {
        self.shape(text, size, font, bold)
            .layout_runs()
            .next()
            .map_or(0., |run| run.line_w)
    }
    fn text(&mut self, r: Rect, text: &str, size: f32, font: &str, c: Color, bold: bool) {
        if r.2 < 1. || r.3 < 1. {
            return;
        }
        let buffer = self.shape(text, size, font, bold);
        self.draw_buffer(r, buffer, size, c, None);
    }
    fn draw_buffer(
        &mut self,
        r: Rect,
        buffer: Rc<Buffer>,
        size: f32,
        c: Color,
        offset: Option<f32>,
    ) {
        let line = size * 1.25;
        for run in buffer.layout_runs() {
            let x = (r.0 + offset.unwrap_or_else(|| ((r.2 - run.line_w) * 0.5).max(0.))).round();
            let y = (r.1 + (r.3 - line) * 0.5 + run.line_y).round();
            for item in run.glyphs {
                let ph = item.physical((x, y), 1.);
                let start = self.profile_glyphs.then(std::time::Instant::now);
                let glyph = self.glyph(ph.cache_key);
                if let Some(start) = start {
                    crate::startup::glyph(start);
                }
                let Some(g) = glyph else {
                    continue;
                };
                let left = (ph.x + g.left) as f32;
                let top = (ph.y - g.top) as f32;
                // Clip both the glyph and its atlas coordinates to the widget.
                let x0 = left.max(r.0.round());
                let y0 = top.max(r.1.round());
                let w = (left + g.uv.2).min((r.0 + r.2).round()) - x0;
                let h = (top + g.uv.3).min((r.1 + r.3).round()) - y0;
                if w > 0. && h > 0. {
                    self.quad(
                        Rect(x0, y0, w, h),
                        Rect(g.uv.0 + x0 - left, g.uv.1 + y0 - top, w, h),
                        [0., 0., g.kind, 0.],
                        [c; 3],
                    )
                }
            }
        }
    }
    pub fn image_fd(&self) -> i32 {
        self.loader.as_ref().map_or(-1, Loader::fd)
    }
    /// No GL operations until the next surface has a current context.
    pub fn collect_images(&mut self) -> bool {
        let Some(loader) = self.loader.as_mut() else {
            return false;
        };
        let batch = loader.collect();
        let disconnected = loader.disconnected;
        if disconnected {
            eprintln!("Image worker disconnected; using placeholders");
            self.loader = None;
            self.image_worker_failed = true;
        }
        let changed = disconnected || !batch.is_empty();
        if changed {
            // A hidden view can defer upload across several worker wakeups.
            self.ready.extend(batch);
        }
        changed
    }
    fn trim_textures(&mut self, limit: usize) {
        // Only called from draw, with the renderer's context current.
        while self.textures.len() > limit {
            let oldest = self
                .textures
                .iter()
                .min_by_key(|(_, (_, age))| *age)
                .unwrap()
                .0
                .clone();
            if let Some((Some(texture), _)) = self.textures.remove(&oldest) {
                unsafe { self.gl.delete_texture(texture.handle) };
            }
        }
    }
    fn upload(&mut self) {
        // SAFETY: draw has made this renderer's context current. The previous
        // frame is flushed. Each upload owns a tightly packed RGBA8 buffer.
        unsafe {
            let mut ready = std::mem::take(&mut self.ready);
            for (path, pixels) in ready.drain(..) {
                if path.starts_with("notification:")
                    && self.notification_key.as_ref() != Some(&path)
                {
                    continue;
                }
                self.trim_textures(self.texture_limit - 1);
                let tex = pixels.and_then(|p| {
                    let g = &self.gl;
                    let handle = g.create_texture().ok()?;
                    g.bind_texture(gl::TEXTURE_2D, Some(handle));
                    for param in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T] {
                        g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::CLAMP_TO_EDGE as i32);
                    }
                    g.tex_parameter_i32(
                        gl::TEXTURE_2D,
                        gl::TEXTURE_MIN_FILTER,
                        gl::LINEAR_MIPMAP_LINEAR as i32,
                    );
                    g.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
                    g.tex_image_2d(
                        gl::TEXTURE_2D,
                        0,
                        gl::RGBA8 as i32,
                        p.width as i32,
                        p.height as i32,
                        0,
                        gl::RGBA,
                        gl::UNSIGNED_BYTE,
                        gl::PixelUnpackData::Slice(Some(&p.bytes)),
                    );
                    g.generate_mipmap(gl::TEXTURE_2D);
                    Some(Texture {
                        handle,
                        aspect: p.width as f32 / p.height as f32,
                        tone_range: p.tone_range,
                    })
                });
                self.tick += 1;
                self.textures.insert(path, (tex, self.tick));
            }
            self.ready = ready;
            self.gl
                .bind_texture(gl::TEXTURE_2D, Some(self.glyph_texture));
        }
    }
    fn image_loader(&mut self) -> Option<&mut Loader> {
        if self.image_worker_failed {
            return None;
        }
        if self.loader.is_none() {
            match Loader::new() {
                Ok(loader) => self.loader = Some(loader),
                Err(error) => {
                    eprintln!("Image worker unavailable: {error}; using placeholders");
                    self.image_worker_failed = true;
                }
            }
        }
        self.loader.as_mut()
    }

    /// The standalone wallpaper picker owns a fixed catalog. Keep its full
    /// preview set for this renderer's lifetime, with the usual space for
    /// other artwork. Decode requests remain bounded by the worker capacity.
    pub fn preload_wallpapers(&mut self, paths: &[String]) {
        let mut seen = HashSet::new();
        let paths: VecDeque<_> = paths
            .iter()
            .filter(|path| seen.insert(path.as_str()))
            .cloned()
            .collect();
        self.texture_limit = MAX_TEXTURES.saturating_add(paths.len());
        if !paths.is_empty() {
            self.preload = Some(paths);
        }
    }

    pub fn end_wallpaper_preload(&mut self) {
        self.preload = None;
        self.texture_limit = MAX_TEXTURES;
    }

    fn advance_preload(&mut self) {
        let Some(mut paths) = self.preload.take() else {
            return;
        };
        // Visible images were requested during the current draw. Fill the
        // remaining worker slots with catalog entries in the background.
        self.image_loader();
        let Some(loader) = self.loader.as_mut() else {
            return;
        };
        while let Some(path) = paths.front() {
            if !self.textures.contains_key(path) && !loader.request(path) {
                break;
            }
            paths.pop_front();
        }
        if !paths.is_empty() || loader.has_pending() {
            self.waiting = true;
            self.preload = Some(paths);
        } else if std::env::var_os("SHELL_LAB_TRACE").is_some() {
            eprintln!(
                "Wallpaper preview preload complete: {} cached entries",
                self.textures.len()
            );
        }
    }

    fn image(
        &mut self,
        key: &str,
        path: &str,
        r: Rect,
        radius: f32,
        tint: Option<(Color, Color)>,
    ) -> bool {
        let Some((texture, age)) = self.textures.get_mut(key) else {
            let Some(loader) = self.image_loader() else {
                return false;
            };
            loader.request_key(key, path);
            self.waiting = true;
            return false;
        };
        self.tick += 1;
        *age = self.tick;
        let Some(t) = *texture else { return false };
        if r.2 <= 0. || r.3 <= 0. {
            return false;
        }
        let ratio = r.2 / r.3 / t.aspect;
        let u = ratio.min(1.);
        let v = ratio.recip().min(1.);
        let side = SIDE as f32;
        // quad normalizes UV coordinates against the glyph atlas side.
        let uv = Rect(
            (1. - u) * 0.5 * side,
            (1. - v) * 0.5 * side,
            u * side,
            v * side,
        );
        self.flush();
        // SAFETY: both handles belong to this current context. Flush the image
        // before restoring the atlas used for subsequent glyph uploads.
        unsafe { self.gl.bind_texture(gl::TEXTURE_2D, Some(t.handle)) }
        if let Some((color, background)) = tint {
            let [low, high] = t.tone_range;
            self.quad(
                r,
                uv,
                [radius, 0., 4., 0.],
                [color, background, [low, high, 0., 0.]],
            );
        } else {
            self.quad(r, uv, [radius, 0., 3., 0.], [[0.; 4]; 3]);
        }
        self.flush();
        unsafe {
            self.gl
                .bind_texture(gl::TEXTURE_2D, Some(self.glyph_texture))
        }
        true
    }
    pub fn counts(&self) -> (usize, usize) {
        (
            self.atlas.len(),
            self.textures
                .values()
                .filter(|(tex, _)| tex.is_some())
                .count(),
        )
    }
    pub fn draw(&mut self, commands: &[Paint], w: i32, h: i32, scale: f32, font: &str) {
        unsafe {
            let g = &self.gl;
            g.viewport(0, 0, w, h);
            g.clear_color(0., 0., 0., 0.);
            g.clear(gl::COLOR_BUFFER_BIT);
            g.uniform_2_f32(Some(&self.screen), w as f32, h as f32);
        }
        self.calls = 0;
        self.waiting = false;
        if !self.ready.is_empty() || self.textures.len() > self.texture_limit {
            // A resident wallpaper picker can close with more textures than
            // the normal cache holds. Evict only with the GL context current.
            self.trim_textures(self.texture_limit);
            self.upload();
        }
        let physical = |r: Rect| Rect(r.0 * scale, r.1 * scale, r.2 * scale, r.3 * scale);
        let mut frame_pending = false;
        let mut clips = Vec::new();
        self.clip = None;
        self.corners = [None; 4];
        for p in commands {
            match p {
                Paint::Corners(values) => {
                    frame_pending = true;
                    self.corners = values.map(|v| v.map(|n| n as f32 * scale))
                }
                Paint::PushClip(rect) => {
                    clips.push(self.clip);
                    self.clip = Some(physical(*rect));
                }
                Paint::PopClip => self.clip = clips.pop().expect("balanced viewport"),
                Paint::Image(rect, path, radius, fallback) => {
                    if !self.image(path, path, physical(*rect), radius * scale, None)
                        && let Some((label, size, color)) = fallback
                    {
                        self.text(physical(*rect), label, size * scale, font, *color, false)
                    }
                }
                Paint::TintedImage(rect, path, radius, color, background) => {
                    self.image(
                        path,
                        path,
                        physical(*rect),
                        radius * scale,
                        Some((*color, *background)),
                    );
                }
                Paint::NotificationIcon(rect, key, icon, radius) => {
                    if self.notification_key.as_ref() != Some(key) {
                        self.flush();
                        if let Some(old) = self.notification_key.replace(key.clone())
                            && let Some((Some(texture), _)) = self.textures.remove(&old)
                        {
                            // This draw has the shared GL context current.
                            unsafe { self.gl.delete_texture(texture.handle) };
                        }
                    }
                    let path = match icon {
                        crate::notifications::Icon::File(path) => path,
                        crate::notifications::Icon::Pixels(pixels) => {
                            if !self.textures.contains_key(key) {
                                self.flush();
                                self.ready.push((key.clone(), Some((**pixels).clone())));
                                self.upload();
                            }
                            key
                        }
                    };
                    self.image(key, path, physical(*rect), radius * scale, None);
                }
                Paint::TraySource(rect, key, icon, radius, tint) => {
                    let path = match icon {
                        crate::images::Source::File(path) => path,
                        crate::images::Source::Pixels(pixels) => {
                            if !self.textures.contains_key(key) {
                                self.flush();
                                self.ready.push((key.clone(), Some((**pixels).clone())));
                                self.upload();
                            }
                            key
                        }
                    };
                    self.image(key, path, physical(*rect), radius * scale, *tint);
                }
                Paint::Artwork {
                    bounds,
                    path,
                    key,
                    radius,
                    fallback_size,
                    fallback_color,
                } => {
                    if !self.image(key, path, physical(*bounds), radius * scale, None) {
                        self.text(
                            physical(*bounds),
                            "♪",
                            fallback_size * scale,
                            font,
                            *fallback_color,
                            false,
                        );
                    }
                }
                // Negative kind selects a solid fill with two stroke colors.
                Paint::GradientFrame(r, fill, radius, border, g) => {
                    frame_pending = false;
                    self.quad(
                        physical(*r),
                        Rect::default(),
                        [
                            radius * scale,
                            border * scale,
                            -1.,
                            (g.angle.rem_euclid(360) as f32).to_radians(),
                        ],
                        [*fill, g.end, g.start],
                    );
                }
                Paint::Box(r, a, b, radius, border, edge) => {
                    let corners = self.corners;
                    if !frame_pending {
                        self.corners = [None; 4];
                    }
                    self.quad(
                        physical(*r),
                        Rect::default(),
                        [radius * scale, border * scale, 0., 0.],
                        [*a, *b, *edge],
                    );
                    self.corners = corners;
                    frame_pending = false;
                }
                Paint::StyledLabel(r, text, size, c, f, bold) => {
                    self.text(physical(*r), text, size * scale, f, *c, *bold)
                }
                Paint::Input(bounds, text, caret, size, color, cursor, all) => {
                    let r = physical(*bounds);
                    let size = size * scale;
                    let width = scale.max(1.);
                    let advance = if *caret == 0 {
                        0.
                    } else {
                        self.measure(&text[..*caret], size, font, false)
                    };
                    let shift = (advance + width - r.2).max(0.);
                    let buffer = self.shape(text, size, font, false);
                    let height = (size * 1.15).min(r.3);
                    let y = r.1 + (r.3 - height) * 0.5;
                    if *all {
                        let mut tint = *cursor;
                        tint[3] *= 0.30;
                        self.quad(
                            Rect(r.0, y, advance.min(r.2), height),
                            Rect::default(),
                            [0.; 4],
                            [tint; 3],
                        );
                    }
                    self.draw_buffer(r, buffer, size, *color, Some(-shift));
                    if cursor[3] > 0. {
                        self.quad(
                            Rect((r.0 + advance - shift).round(), y, width, height),
                            Rect::default(),
                            [0.; 4],
                            [*cursor; 3],
                        );
                    }
                }
                Paint::Flow(r, text, size, c, wrap) => {
                    let r = physical(*r);
                    let size = size * scale;
                    let line = size * 1.25;
                    let limit = if *wrap {
                        ((r.3 / line).floor() as usize).max(1)
                    } else {
                        1
                    };
                    let lines = crate::layout::fit_lines(text, r.2, limit, |s| {
                        self.measure(s, size, font, false)
                    });
                    let height = line.min(r.3);
                    let mut row = Rect(
                        r.0,
                        r.1 + (r.3 - height * lines.len() as f32) * 0.5,
                        r.2,
                        height,
                    );
                    for text in lines {
                        self.text(row, &text, size, font, *c, false);
                        row.1 += height;
                    }
                }
                Paint::LeftLabel(r, text, size, color) => {
                    let r = physical(*r);
                    let size = size * scale;
                    let lines = crate::layout::fit_lines(text, r.2, 1, |text| {
                        self.measure(text, size, font, false)
                    });
                    if let Some(text) = lines.first() {
                        let buffer = self.shape(text, size, font, false);
                        self.draw_buffer(r, buffer, size, *color, Some(0.));
                    }
                }
                Paint::RightLabel(r, text, size, color) => {
                    let r = physical(*r);
                    if r.2 >= 1. && r.3 >= 1. {
                        let size = (size * scale).min(r.3 / 1.25);
                        let width = self.measure(text, size, font, false);
                        let size = size * (r.2 / width.max(1.)).min(1.);
                        let buffer = self.shape(text, size, font, false);
                        let width = buffer.layout_runs().next().map_or(0., |run| run.line_w);
                        self.draw_buffer(r, buffer, size, *color, Some((r.2 - width).max(0.)));
                    }
                }
                Paint::Label(r, text, size, c) => {
                    self.text(physical(*r), text, size * scale, font, *c, false)
                }
            }
        }
        self.flush();
        self.advance_preload();
        self.profile_glyphs = false;
    }
}
#[cfg(test)]
mod tests;
