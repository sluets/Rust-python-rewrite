//! One GL context and atlas for every surface. The platform makes the context
//! current before construction and each draw. Context destruction frees GPU objects.
use crate::{config::Color, egl, layout::Rect, widgets::Paint};
use cosmic_text::{
    Attrs, Buffer, CacheKey, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
};
use glow::{self as gl, HasContext};
use std::{collections::HashMap, rc::Rc};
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
}
pub struct Renderer {
    glyph_texture: gl::Texture,
    textures: HashMap<String, (Option<Texture>, u64)>,
    tick: u64,
    loader: Option<Loader>,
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
    pub fn new(software: bool) -> Self {
        unsafe {
            let g = gl::Context::from_loader_function(egl::load);
            let name = g.get_parameter_string(gl::RENDERER);
            let version = g.get_parameter_string(gl::VERSION);
            eprintln!("{name} / {version}");
            assert!(version.contains("OpenGL ES 3"), "GLES 3 required");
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
                assert!(
                    software,
                    "software renderer refused (use --allow-software for diagnostics)"
                );
                eprintln!("Diagnostic software rendering enabled");
            }
            let program = g.create_program().unwrap();
            for (kind, src) in [
                (gl::VERTEX_SHADER, include_str!("vertex.glsl")),
                (gl::FRAGMENT_SHADER, include_str!("fragment.glsl")),
            ] {
                let shader = g.create_shader(kind).unwrap();
                g.shader_source(shader, src);
                g.compile_shader(shader);
                assert!(
                    g.get_shader_compile_status(shader),
                    "{}",
                    g.get_shader_info_log(shader)
                );
                g.attach_shader(program, shader);
                g.delete_shader(shader);
            }
            g.link_program(program);
            assert!(
                g.get_program_link_status(program),
                "{}",
                g.get_program_info_log(program)
            );
            g.use_program(Some(program));
            g.bind_vertex_array(Some(g.create_vertex_array().unwrap()));
            g.bind_buffer(gl::ARRAY_BUFFER, Some(g.create_buffer().unwrap()));
            for i in 0..7 {
                g.enable_vertex_attrib_array(i);
                g.vertex_attrib_pointer_f32(i, 4, gl::FLOAT, false, 112, i as i32 * 16)
            }
            let glyph_texture = g.create_texture().unwrap();
            g.bind_texture(gl::TEXTURE_2D, Some(glyph_texture));
            g.tex_storage_2d(gl::TEXTURE_2D, 1, gl::RGBA8, SIDE, SIDE);
            for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32)
            }
            g.enable(gl::BLEND);
            g.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            Self {
                glyph_texture,
                textures: HashMap::new(),
                tick: 0,
                loader: None,
                ready: Vec::new(),
                waiting: false,
                calls: 0,
                labels: HashMap::new(),
                screen: g.get_uniform_location(program, "screen").unwrap(),
                gl: g,
                fonts: FontSystem::new(),
                raster: SwashCache::new(),
                atlas: HashMap::new(),
                x: 0,
                y: 0,
                row: 0,
                vertices: vec![],
                clip: None,
                corners: [None; 4],
            }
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
                let Some(g) = self.glyph(ph.cache_key) else {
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
        let changed = !batch.is_empty();
        if changed {
            // A hidden view can defer upload across several worker wakeups.
            self.ready.extend(batch);
        }
        changed
    }
    fn upload(&mut self) {
        // SAFETY: draw has made this renderer's context current. The previous
        // frame is flushed. Each upload owns a tightly packed RGBA8 buffer.
        unsafe {
            for (path, pixels) in self.ready.drain(..) {
                if self.textures.len() >= MAX_TEXTURES {
                    let oldest = self
                        .textures
                        .iter()
                        .min_by_key(|(_, (_, age))| *age)
                        .unwrap()
                        .0
                        .clone();
                    if let Some((Some(t), _)) = self.textures.remove(&oldest) {
                        self.gl.delete_texture(t.handle)
                    }
                }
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
                    })
                });
                self.tick += 1;
                self.textures.insert(path, (tex, self.tick));
            }
            self.gl
                .bind_texture(gl::TEXTURE_2D, Some(self.glyph_texture));
        }
    }
    fn image(&mut self, path: &str, r: Rect, radius: f32) -> bool {
        let Some((texture, age)) = self.textures.get_mut(path) else {
            let loader = self
                .loader
                .get_or_insert_with(|| Loader::new().expect("image worker"));
            loader.request(path);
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
        self.quad(r, uv, [radius, 0., 3., 0.], [[0.; 4]; 3]);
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
        if !self.ready.is_empty() {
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
                    if !self.image(path, physical(*rect), radius * scale)
                        && let Some((label, size, color)) = fallback
                    {
                        self.text(physical(*rect), label, size * scale, font, *color, false)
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
                Paint::Label(r, text, size, c) => {
                    self.text(physical(*r), text, size * scale, font, *c, false)
                }
            }
        }
        self.flush();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, mock::MockProvider, state::Action, ui::View};
    fn settle(renderer: &mut Renderer, paint: &[Paint], w: i32, h: i32, font: &str, name: &str) {
        renderer.draw(paint, w, h, 1., font);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while renderer.waiting {
            assert!(std::time::Instant::now() < until, "image timeout: {name}");
            if renderer.collect_images() {
                renderer.draw(paint, w, h, 1., font);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
    #[test]
    #[ignore = "requires Mesa surfaceless EGL"]
    fn pixels() {
        let display = egl::Display::new(None);
        let mut win = display.offscreen();
        win.current(1440, 700);
        let mut renderer = Renderer::new(true);
        // GL readback begins in the lower left. Verify top-left vs bottom-left,
        // then two intersecting clips at non-integer output scale.
        let mut shape = crate::widgets::Scene::default();
        let white = [1.; 4];
        let area = Rect(0., 0., 32., 32.);
        shape
            .paint
            .push(Paint::Corners([Some(14), Some(0), Some(9), Some(0)]));
        shape.shape(area, white, white, 0.);
        let read = |renderer: &mut Renderer, commands: &[Paint]| {
            renderer.draw(commands, 48, 48, 1.5, "sans");
            let mut data = vec![0; 48 * 48 * 4];
            unsafe {
                renderer.gl.read_pixels(
                    0,
                    0,
                    48,
                    48,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    gl::PixelPackData::Slice(Some(&mut data)),
                );
            }
            move |x: usize, y: usize| data[((47 - y) * 48 + x) * 4 + 3]
        };
        let a = read(&mut renderer, &shape.paint);
        assert_eq!([a(0, 0), a(47, 0), a(47, 47), a(0, 47)], [0, 255, 0, 255]);
        shape.paint.clear();
        shape.begin_clip(Rect(8., 0., 24., 32.));
        shape.begin_clip(Rect(0., 8., 16., 16.));
        shape.shape(area, white, white, 0.);
        shape.end_clip();
        shape.end_clip();
        let a = read(&mut renderer, &shape.paint);
        assert_eq!(
            [a(11, 12), a(12, 12), a(23, 35), a(24, 35), a(23, 36)],
            [0, 255, 255, 0, 0]
        );
        let mut asymmetric = Config::fixture();
        asymmetric.theme.radius_top_left = Some(0);
        asymmetric.theme.radius_bottom_left = Some(16);
        let scene = crate::widgets::Scene::frame(32., 32., &asymmetric.theme);
        let a = read(&mut renderer, &scene.paint);
        assert!(a(0, 0) > 200 && a(0, 47) == 0);
        let mut cfg = Config::fixture();
        cfg.bar.modules.insert(3, crate::config::Module::Tray);
        let model = MockProvider::default();
        let view = View {
            config: &cfg,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        let mut changed = MockProvider::default();
        changed.activate(Action::Round, cfg.theme.animation_ms);
        changed.activate(Action::Fade, cfg.theme.animation_ms);
        changed.settle();
        let after = View {
            model: changed.snapshot(),
            ..view
        };
        let mut vertical = Config::fixture();
        vertical.theme.border_gradient.as_mut().unwrap().angle = 90;
        let mut launcher = MockProvider::default();
        launcher.activate(Action::Toggle(0), 0);
        launcher.focus_search(true);
        for ch in "fire".chars() {
            launcher.search_key(crate::input::Key::Text(ch), 6);
        }
        launcher.search_key(crate::input::Key::Down, 6);
        let filtered = View {
            model: launcher.snapshot(),
            ..view
        }
        .preview(0, 460., 400.);
        launcher.search_key(crate::input::Key::Text('z'), 6);
        let empty = View {
            model: launcher.snapshot(),
            ..view
        }
        .preview(0, 460., 400.);
        launcher.search_key(crate::input::Key::Clear, 6);
        launcher.search_key(crate::input::Key::PageDown, 6);
        let scrolled = View {
            model: launcher.snapshot(),
            ..view
        }
        .preview(0, 460., 400.);
        let mut alt = MockProvider::default();
        alt.activate(Action::Toggle(6), 0);
        alt.activate(Action::Menu(Some(3)), 0);
        alt.activate(Action::Track(1), 0);
        let extra = View {
            model: alt.snapshot(),
            ..view
        };
        let mut demo = MockProvider::default();
        demo.activate(Action::LabPage(1), 0);
        let samples = View {
            model: demo.snapshot(),
            ..view
        }
        .lab(780., 700.);
        demo.activate(Action::LabPage(2), 0);
        let motion = View {
            model: demo.snapshot(),
            ..view
        }
        .lab(780., 700.);
        demo.scenario("crowded").unwrap();
        let crowded = View {
            model: demo.snapshot(),
            ..view
        }
        .preview(6, 396., 296.);
        let mut diagnostic = view.preview(5, 460., 224.);
        crate::diagnostics::DebugOptions {
            layout: true,
            input: true,
            render: false,
        }
        .annotate(&mut diagnostic, (460., 224.), None, &Default::default());
        asymmetric.views[3].1.radius_top_left = Some(0);
        asymmetric.views[3].1.radius_top_right = Some(36);
        asymmetric.views[3].1.radius_bottom_left = Some(36);
        asymmetric.views[3].1.radius_bottom_right = Some(0);
        let mut focus = View {
            config: &asymmetric,
            ..view
        }
        .preview(3, 540., 296.);
        assert!(focus.focus_ring(Action::Choose(3, 1), cfg.theme.foreground));
        let mut tool = MockProvider::default();
        use crate::tools::Tool;
        for k in "128*4=".chars() {
            tool.activate(Action::Calc(k), 0);
        }
        let window = |m: &MockProvider, i, w, h| {
            View {
                model: m.snapshot(),
                ..view
            }
            .preview(i, w, h)
        };
        let calc = window(&tool, 8, 360., 452.);
        tool.activate(Action::Time(Tool::Run), 0);
        let timer = window(&tool, 9, 444., 324.);
        tool.activate(Action::Time(Tool::Page(1)), 0);
        let stopwatch = window(&tool, 9, 444., 324.);
        tool.activate(Action::Time(Tool::Page(2)), 0);
        tool.activate(Action::Toggle(9), 0);
        tool.activate(Action::Time(Tool::Watch), 0);
        tool.activate(Action::Time(Tool::Edit), 0);
        for c in "3:30am".chars() {
            tool.activate(Action::Time(Tool::Type(crate::input::Key::Text(c))), 0);
        }
        let editing = window(&tool, 9, 444., 324.);
        tool.activate(Action::Time(Tool::Arm), 0);
        let alarm = window(&tool, 9, 444., 324.);
        let mut with_timer = Config::fixture();
        with_timer
            .bar
            .modules
            .insert(3, crate::config::Module::Timer);
        let timer_bar = View {
            config: &with_timer,
            model: tool.snapshot(),
            ..view
        }
        .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b));
        assert!(timer_bar.hits.iter().any(|(_, a)| *a == Action::Toggle(9)));

        tool.expire_timer();
        let done = window(&tool, 2, 356., 118.);
        assert_eq!(done.hit(128., 50.), Some(Action::Close(2)));
        // Optional visual check using actual module advances and the same margin calculation
        // as the Wayland adapter. This models one otherwise unreserved desktop.
        if let Ok(dir) = std::env::var("CAPTURE_MENUS") {
            let live = Config::read().unwrap();
            let b = &live.bar;
            let width = 1280 - 2 * b.margin;
            let height = b.height as i32;
            for index in 4..=6 {
                let mut snapshot = MockProvider::default();
                let button = crate::bar_menu::button(index).unwrap();
                let toggle = crate::bar_menu::click(button, false, b.left_click_menus).unwrap();
                assert_eq!(toggle, Action::Toggle(index));
                snapshot.activate(toggle, 0);
                let panel = View {
                    config: &live,
                    model: snapshot.snapshot(),
                    hover: Some(button),
                    pressed: None,
                };
                let bar = panel.bar(width as f32, height as f32, |s, z, f, b| {
                    renderer.measure(s, z, f, b)
                });
                let (layout, style) = &live.views[index];
                let pos = crate::bar_menu::Anchor::read(1, index, &bar, width, height)
                    .unwrap()
                    .placement(b, layout);
                let top = pos.top
                    + if b.reserve_space {
                        b.margin + height
                    } else {
                        0
                    };
                let menu = View {
                    hover: None,
                    ..panel
                }
                .preview(index, pos.width as f32, layout.height as f32);
                let mut output = image::RgbaImage::from_pixel(
                    1280,
                    (top + layout.height as i32 + 12) as u32,
                    image::Rgba([22, 24, 28, 255]),
                );
                for (scene, x, y, w, h, font) in [
                    (bar, b.margin, b.margin, width, height, &live.theme.font),
                    (
                        menu,
                        pos.left,
                        top,
                        pos.width as i32,
                        layout.height as i32,
                        &style.font,
                    ),
                ] {
                    assert!(w <= 1440 && h <= 700 && y >= 0);
                    settle(&mut renderer, &scene.paint, w, h, font, "bar menu");
                    let mut pixels = image::RgbaImage::new(w as u32, h as u32);
                    // SAFETY: the current test framebuffer covers this size and RGBA8
                    // matches the tightly packed, four-byte aligned destination.
                    unsafe {
                        renderer.gl.read_pixels(
                            0,
                            0,
                            w,
                            h,
                            gl::RGBA,
                            gl::UNSIGNED_BYTE,
                            gl::PixelPackData::Slice(Some(pixels.as_mut())),
                        )
                    }
                    image::imageops::flip_vertical_in_place(&mut pixels);
                    image::imageops::overlay(&mut output, &pixels, x.into(), y.into());
                }
                output
                    .save(format!("{dir}/{}.png", crate::config::FILES[index]))
                    .unwrap();
            }
        }
        // Opt-in comparison using the shipped config and the same model/context.
        // Ordinary regression tests remain independent of personal TOML edits.
        if let Ok(dir) = std::env::var("CAPTURE_THEMES") {
            for palette in include_str!("editor/bundled.txt").lines() {
                let themed = Config::load(|file| {
                    let path = if file == "theme" {
                        format!("config/themes/{palette}.toml")
                    } else {
                        format!("config/{file}.toml")
                    };
                    std::fs::read_to_string(path).map_err(|e| e.to_string())
                })
                .unwrap();
                let themed_view = View {
                    config: &themed,
                    ..view
                };
                let theme = &themed.views[3].1;
                assert!(
                    themed
                        .views
                        .iter()
                        .all(|(_, t)| t.background == themed.theme.background
                            && t.accent == themed.theme.accent)
                );
                for (name, w, h, scene) in [
                    (
                        "long-bar",
                        1440,
                        38,
                        View {
                            model: alt.snapshot(),
                            ..themed_view
                        }
                        .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b)),
                    ),
                    (
                        "long",
                        460,
                        224,
                        View {
                            model: alt.snapshot(),
                            ..themed_view
                        }
                        .preview(5, 460., 224.),
                    ),
                    ("tray", 396, 296, themed_view.preview(6, 396., 296.)),
                    ("power", 540, 296, themed_view.preview(3, 540., 296.)),
                    ("media", 460, 224, themed_view.preview(5, 460., 224.)),
                    (
                        "bar",
                        1440,
                        38,
                        View {
                            hover: Some(Action::Network),
                            ..themed_view
                        }
                        .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b)),
                    ),
                ] {
                    settle(&mut renderer, &scene.paint, w, h, &theme.font, palette);
                    let mut bytes = vec![0; (w * h * 4) as usize];
                    unsafe {
                        renderer.gl.read_pixels(
                            0,
                            0,
                            w,
                            h,
                            gl::RGBA,
                            gl::UNSIGNED_BYTE,
                            gl::PixelPackData::Slice(Some(&mut bytes)),
                        );
                    }
                    let row = (h / 2 * w * 4) as usize;
                    let gradient = theme.border_gradient.unwrap();
                    for (pos, color) in [
                        (row, gradient.start),
                        (row + (w as usize - 1) * 4, gradient.end),
                    ] {
                        for (byte, expected) in bytes[pos..pos + 3].iter().zip(color) {
                            assert!(
                                (*byte as f32 - expected * 255.).abs() < 2.,
                                "{palette} {name}"
                            );
                        }
                    }
                    std::fs::write(format!("{dir}/{palette}-{name}.rgba"), bytes).unwrap();
                }
            }
        }
        let mut editor =
            crate::editor::ThemeEditor::open(std::path::Path::new("tests/theme"), None).unwrap();
        renderer.load_editor_fonts(&mut editor);
        editor.click(crate::editor::Control::Role(3));
        let selected_scene = editor.scene((880., 668.), None, None, &cfg.theme);
        editor.click(crate::editor::Control::Font);
        let fonts_scene = editor.scene((880., 668.), None, None, &cfg.theme);
        editor.click(crate::editor::Control::Presets);
        let presets_scene = editor.scene((880., 668.), None, None, &cfg.theme);
        let mut overflow = MockProvider::default();
        overflow.scenario("long-text").unwrap();
        let long = View {
            model: overflow.snapshot(),
            ..view
        };
        let mut baseline = vec![];
        for (name, w, h, scene) in [
            (
                "theme-editor",
                880,
                668,
                crate::editor::ThemeEditor::open(std::path::Path::new("tests/theme"), None)
                    .unwrap()
                    .scene((880., 668.), None, None, &cfg.theme),
            ),
            ("theme-presets", 880, 668, presets_scene),
            ("theme-selected", 880, 668, selected_scene),
            ("theme-fonts", 880, 668, fonts_scene),
            ("lab", 780, 700, view.lab(780., 700.)),
            ("calculator", 360, 452, calc),
            ("timer", 444, 324, timer),
            ("stopwatch", 444, 324, stopwatch),
            ("editing", 444, 324, editing),
            ("alarm", 444, 324, alarm),
            ("timer-done", 356, 118, done),
            ("timer-bar", 1440, 38, timer_bar),
            ("focus", 540, 296, focus),
            ("samples", 780, 700, samples),
            ("motion", 780, 700, motion),
            ("crowded", 396, 296, crowded),
            ("debug", 460, 224, diagnostic),
            ("after", 780, 700, after.lab(780., 700.)),
            ("filtered", 460, 400, filtered),
            ("empty", 460, 400, empty),
            ("scrolled", 460, 400, scrolled),
            ("long-launcher", 460, 400, long.preview(0, 460., 400.)),
            ("long-notice", 356, 118, long.preview(2, 356., 118.)),
            ("launcher", 460, 400, view.preview(0, 460., 400.)),
            ("wallpaper", 820, 384, view.preview(1, 820., 384.)),
            ("notifications", 356, 118, view.preview(2, 356., 118.)),
            ("power", 540, 296, view.preview(3, 540., 296.)),
            ("clock", 392, 440, view.preview(4, 392., 440.)),
            ("media", 460, 224, view.preview(5, 460., 224.)),
            ("tray", 396, 296, view.preview(6, 396., 296.)),
            ("menu", 396, 296, extra.preview(6, 396., 296.)),
            (
                "long-bar",
                1440,
                38,
                extra.bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
            ),
            ("long", 460, 224, extra.preview(5, 460., 224.)),
            ("burst", 400, 358, view.preview(7, 400., 358.)),
            (
                "bar",
                1440,
                38,
                view.bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
            ),
            (
                "vertical",
                1440,
                38,
                View {
                    config: &vertical,
                    ..view
                }
                .bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
            ),
            (
                "wifi",
                1440,
                38,
                View {
                    hover: Some(Action::Network),
                    ..view
                }
                .bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
            ),
        ] {
            settle(&mut renderer, &scene.paint, w, h, &cfg.theme.font, name);
            assert!(renderer.textures.values().all(|(tex, _)| tex.is_some()));
            let mut bytes = vec![0; (w * h * 4) as usize];
            unsafe {
                renderer.gl.read_pixels(
                    0,
                    0,
                    w,
                    h,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    gl::PixelPackData::Slice(Some(&mut bytes)),
                );
                assert_eq!(renderer.gl.get_error(), gl::NO_ERROR)
            }
            if name == "vertical" {
                let bottom = &bytes[720 * 4..][..4];
                let top = &bytes[(37 * 1440 + 720) * 4..][..4];
                assert!(top[0] > 240 && top[2] < 55 && bottom[0] < 140 && bottom[2] > 145);
            }
            if name != "vertical" {
                let row = (h / 2 * w * 4) as usize;
                let left = &bytes[row..][..4];
                let right = &bytes[row + (w as usize - 1) * 4..][..4];
                assert!(left[0] > 240 && left[2] < 55 && right[0] < 140 && right[2] > 145);
            }
            if name == "lab" {
                baseline = bytes.clone()
            }
            if name == "after" {
                for x in [32, 276] {
                    let diff = (205..430)
                        .flat_map(|y| (x..x + 228).map(move |col| (y * 780 + col) * 4))
                        .filter(|&k| bytes[k] != baseline[k])
                        .count();
                    assert!(diff > 1000, "sample at {x} changed only {diff} pixels");
                }
            }
            assert_eq!(bytes[3], 0);
            assert!(bytes.chunks_exact(4).filter(|p| p[0] > 200).count() > 100);
            assert!(renderer.atlas.len() > 10);
            let sizes = (renderer.atlas.len(), renderer.labels.len());
            renderer.draw(&scene.paint, w, h, 1., &cfg.theme.font);
            assert_eq!(sizes, (renderer.atlas.len(), renderer.labels.len()));
            if let Ok(dir) = std::env::var("CAPTURE") {
                std::fs::write(format!("{dir}/{name}.rgba"), bytes).unwrap()
            }
        }

        let paths = &model.snapshot().wallpapers;
        let tiles: Vec<_> = paths
            .iter()
            .map(|p| Paint::Image(Rect(0., 0., 48., 32.), p.clone(), 3., None))
            .collect();
        let font = &cfg.theme.font;
        for page in tiles.chunks(15) {
            renderer.draw(page, 64, 64, 1., font);
        }
        for page in tiles.chunks(15) {
            settle(&mut renderer, page, 64, 64, font, "scroll");
            assert!(renderer.textures.len() <= MAX_TEXTURES);
            assert!(renderer.textures.values().all(|(tex, _)| tex.is_some()));
        }
        assert_eq!(renderer.textures.len(), MAX_TEXTURES);
        assert!(!renderer.textures.contains_key(&paths[0]));
        let last = paths.last().unwrap();
        let handle = renderer.textures[last].0.unwrap().handle;
        renderer.draw(&tiles[60..], 64, 64, 1., font);
        assert!(!renderer.waiting);
        assert_eq!(handle, renderer.textures[last].0.unwrap().handle);
        settle(&mut renderer, &tiles[..1], 64, 64, font, "reload");
        assert!(renderer.textures[&paths[0]].0.is_some());
        let bad = "assets/missing.png";
        settle(
            &mut renderer,
            &[Paint::Image(Rect(0., 0., 48., 32.), bad.into(), 3., None)],
            64,
            64,
            font,
            "missing",
        );
        assert!(renderer.textures[bad].0.is_none());
        // SAFETY: the offscreen context remains current throughout the test.
        assert_eq!(unsafe { renderer.gl.get_error() }, gl::NO_ERROR);
    }
}
