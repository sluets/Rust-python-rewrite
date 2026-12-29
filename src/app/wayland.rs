//! Native Wayland protocol dispatch.
use super::*;

// Keep generated protocol boilerplate out of the event handlers.
macro_rules! handler{
 ($module:ident,$ty:ident,$data:ty,|$app:ident,$object:ident,$event:ident,$id:ident,$q:ident|$body:block)=>{
 impl Dispatch<$module::$ty,$data> for App{
 fn event($app:&mut Self,$object:&$module::$ty,$event:$module::Event,$id:&$data,_:&Connection,$q:&Q)$body
 }
 }}
delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_region::WlRegion);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
handler!(
    wl_surface,
    WlSurface,
    dismiss::Output,
    |_a, _o, _e, _id, _q| {}
);
handler!(
    layer,
    ZwlrLayerSurfaceV1,
    dismiss::Output,
    |a, o, e, id, q| {
        a.dismiss_event(*id, o, e, q);
    }
);
delegate_noop!(App: ignore layers::ZwlrLayerShellV1);
delegate_noop!(App: ignore fraction_manager::WpFractionalScaleManagerV1);
delegate_noop!(App: ignore wp_viewporter::WpViewporter);
delegate_noop!(App: ignore wp_viewport::WpViewport);
delegate_noop!(App: ignore cursors::WpCursorShapeManagerV1);
delegate_noop!(App: ignore cursor::WpCursorShapeDeviceV1);
handler!(wl_registry, WlRegistry, (), |a, r, e, _id, q| {
    let g = &mut a.globals;
    match e {
        wl_registry::Event::Global {
            name,
            interface,
            version,
        } => match interface.as_str() {
            "wl_compositor" if version >= 4 => {
                g.compositor = Some(r.bind(name, version.min(6), q, ()))
            }
            "wl_shm" => g.shm = Some(r.bind(name, 1, q, ())),
            "wl_data_device_manager" if version >= 2 && (a.bars || a.standalone == Some(0)) => {
                a.clipboard.bind(name, r, q);
                a.clipboard.attach(g.seat.as_ref(), q);
            }
            "wl_output" => {
                g.outputs
                    .insert(name, r.bind(name, version.min(4), q, name));
                a.notification_suspended = false;
            }
            "xdg_wm_base" => g.wm = Some(r.bind(name, version.min(6), q, ())),
            "zwlr_layer_shell_v1" => g.shell = Some(r.bind(name, version.min(4), q, ())),
            "wl_seat" if version >= 5 && g.seat.is_none() => {
                g.seat = Some((name, r.bind::<wl_seat::WlSeat, _, _>(name, 5, q, ())));
                a.clipboard.attach(g.seat.as_ref(), q);
            }
            "wp_viewporter" => g.viewporter = Some(r.bind(name, 1, q, ())),
            "wp_presentation" if a.profile_startup => {
                g.presentation = Some(r.bind(name, version.min(2), q, ()));
            }
            "wp_fractional_scale_manager_v1" => g.fractions = Some(r.bind(name, 1, q, ())),
            "wp_cursor_shape_manager_v1" => g.cursors = Some(r.bind(name, 1, q, ())),
            _ => (),
        },
        wl_registry::Event::GlobalRemove { name } => {
            a.clipboard.remove_manager(name);
            if g.seat.as_ref().is_some_and(|(n, _)| *n == name) {
                a.clipboard.detach();
                if let Some(k) = g.keyboard.take() {
                    k.release()
                }
                if let Some(c) = g.cursor.take() {
                    c.destroy()
                }
                if let Some(p) = g.pointer.take() {
                    p.release()
                }
                if let Some((_, seat)) = g.seat.take() {
                    seat.release()
                }
                a.leave();
                a.dismiss.focused = None;
                a.set_keyboard_focus(None);
                a.keyboard = Default::default();
                return;
            }
            if let Some(out) = g.outputs.remove(&name) {
                a.notification_suspended = false;
                g.output_names.remove(&name);
                if let Some(recovery) = &mut a.wallpaper_recovery {
                    recovery.remove(name);
                }
                a.surfaces.remove(&name);
                a.dismiss.remove(name);
                g.closed.remove(&name);
                a.hidden_bars.remove(&name);
                if a.focus == Some(name) {
                    a.focus = None
                }
                if out.version() >= 3 {
                    out.release()
                }
                a.close_output_menus(name);
            }
        }
        _ => (),
    }
});
handler!(wl_output, WlOutput, Id, |a, _o, e, id, _q| {
    match e {
        wl_output::Event::Name { name } => {
            if let Some(recovery) = &mut a.wallpaper_recovery {
                recovery.add(*id, &name);
            }
            a.globals.output_names.insert(*id, name);
            if a.live_workspaces.is_some()
                && let Some(surface) = a.surfaces.get_mut(id)
            {
                surface.frames.dirty = true;
            }
        }
        wl_output::Event::Scale { factor } => {
            if let Some(s) = a.surfaces.get_mut(id)
                && s.viewport.is_none()
                && s.wl.version() < 6
            {
                s.scale = factor as f32;
                s.frames.dirty = true;
            }
        }
        _ => {}
    }
});
handler!(wl_surface, WlSurface, Id, |a, o, e, id, _q| {
    if let wl_surface::Event::PreferredBufferScale { factor } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && s.wl == *o
        && s.viewport.is_none()
    {
        s.scale = factor as f32;
        s.frames.dirty = true;
    }
});
handler!(fraction, WpFractionalScaleV1, Id, |a, o, e, id, _q| {
    if let fraction::Event::PreferredScale { scale } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && s.fraction.as_ref() == Some(o)
    {
        s.scale = scale as f32 / 120.;
        s.frames.dirty = true;
    }
});
handler!(xdg_wm_base, XdgWmBase, (), |a, o, e, _id, _q| {
    if let xdg_wm_base::Event::Ping { serial } = e {
        o.pong(serial);
        if a.trace {
            eprintln!("Wayland ping answered {serial}");
        }
    }
});
handler!(wp_presentation, WpPresentation, (), |a, _o, e, _id, _q| {
    if let wp_presentation::Event::ClockId { clk_id } = e {
        a.globals.presentation_clock = Some(clk_id);
    }
});
handler!(
    wp_presentation_feedback,
    WpPresentationFeedback,
    u64,
    |a, _o, e, token, _q| {
        let Some(start) = a.globals.presentation_start else {
            return;
        };
        match e {
            wp_presentation_feedback::Event::Presented {
                tv_sec_hi,
                tv_sec_lo,
                tv_nsec,
                ..
            } => {
                a.globals.presentation_start = None;
                if let Some(presentation) = a.globals.presentation.take() {
                    presentation.destroy();
                }
                let seconds = (u64::from(tv_sec_hi) << 32) | u64::from(tv_sec_lo);
                eprintln!("startup presented_frame={token}");
                crate::startup::presented(start, a.globals.presentation_clock, seconds, tv_nsec);
            }
            wp_presentation_feedback::Event::Discarded => {
                // A newer buffer (often the first with icons) can replace
                // the first submission before the next display refresh.
                eprintln!("startup discarded_frame={token}");
            }
            _ => (),
        }
    }
);
handler!(xdg_surface, XdgSurface, Id, |a, o, e, id, _q| {
    if let xdg_surface::Event::Configure { serial } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && matches!(&s.role,Role::Lab(x,_) if x==o)
    {
        o.ack_configure(serial);
        if a.profile_startup && !s.ready {
            crate::startup::stage("surface_configure");
        }
        s.ready = true;
        s.frames.dirty = true;
    }
});
handler!(xdg_toplevel, XdgToplevel, Id, |a, o, e, id, _q| {
    if !matches!(a.surfaces.get(id).map(|s|&s.role),Some(Role::Lab(_,top)) if top==o) {
        return;
    }
    match e {
        xdg_toplevel::Event::Configure {
            width,
            height,
            states,
        } => {
            if let Some(s) = a.surfaces.get_mut(id) {
                s.managed = managed(&states);
                let suspended = states.chunks_exact(4).any(|b| {
                    u32::from_ne_bytes(b.try_into().unwrap())
                        == xdg_toplevel::State::Suspended as u32
                });
                if a.trace && suspended != s.frames.suspended {
                    eprintln!("surface {:?} suspended={suspended}", surface_name(*id));
                }
                s.frames.suspended = suspended;
                if width > 0 {
                    s.width = width
                }
                if height > 0 {
                    s.height = height
                }
            }
        }
        xdg_toplevel::Event::Close => {
            if *id == 0 {
                if a.editor.is_some() {
                    a.dispatch(Action::Theme(editor::Control::Close))
                } else {
                    a.quit = true
                }
            } else {
                a.close_preview(*id)
            }
        }
        _ => (),
    }
});
handler!(layer, ZwlrLayerSurfaceV1, Id, |a, o, e, id, _q| {
    if !matches!(a.surfaces.get(id).map(|s|&s.role),Some(Role::Bar(layer)|Role::Overlay(layer)) if layer==o)
    {
        return;
    }
    match e {
        layer::Event::Configure {
            serial,
            width,
            height,
        } => {
            o.ack_configure(serial);
            let s = a.surfaces.get_mut(id).unwrap();
            if a.profile_startup && !s.ready {
                crate::startup::stage("surface_configure");
            }
            if *id == TOOLTIP {
                if width != 0 {
                    s.width = width as i32;
                }
                if height != 0 {
                    s.height = height as i32;
                }
                s.ready = true;
                s.frames.dirty = true;
                return;
            }
            if *id >= PREVIEW {
                s.width = if width == 0 {
                    a.config.views[(*id - PREVIEW) as usize].0.dimensions().0
                } else {
                    width as i32
                };
                s.height = if height == 0 {
                    s.requested_tray_height.unwrap_or_else(|| {
                        a.config.views[(*id - PREVIEW) as usize].0.dimensions().1 as u32
                    }) as i32
                } else {
                    height as i32
                };
                s.ready = true;
                s.frames.dirty = true;
                return;
            }
            s.width = if width == 0 { 1024 } else { width as i32 };
            s.height = if height == 0 {
                a.config.bar.scale.pixels(a.config.bar.height) as i32
            } else {
                height as i32
            };
            s.ready = true;
            s.frames.dirty = true;
        }
        layer::Event::Closed => {
            if *id == TOOLTIP {
                a.clear_tooltip();
                return;
            }
            if *id == PREVIEW + 2 && a.notification_feed.is_some() {
                // The compositor may withdraw an overlay during output changes.
                // Keep its D-Bus notification live; recreate on a new output or notice.
                a.surfaces.remove(id);
                a.notification_suspended = true;
                if a.focus == Some(*id) {
                    a.focus = None;
                }
                return;
            }
            if *id >= PREVIEW {
                a.close_preview(*id);
                return;
            }
            a.surfaces.remove(id);
            a.globals.closed.insert(*id);
            a.close_output_menus(*id);
            if a.focus == Some(*id) {
                a.focus = None
            }
        }
        _ => (),
    }
});
handler!(wl_callback, WlCallback, (Id, u64), |a, _o, _e, data, _q| {
    if let Some(s) = a.surfaces.get_mut(&data.0) {
        s.frames.completed(data.1, s.scene.animating);
    }
});
handler!(wl_seat, WlSeat, (), |a, seat, e, _id, q| {
    if !a
        .globals
        .seat
        .as_ref()
        .is_some_and(|(_, current)| current == seat)
    {
        return;
    }
    if let wl_seat::Event::Capabilities {
        capabilities: WEnum::Value(c),
    } = e
    {
        if c.contains(wl_seat::Capability::Keyboard) {
            if a.globals.keyboard.is_none() {
                a.globals.keyboard = Some(seat.get_keyboard(q, ()));
            }
        } else if let Some(k) = a.globals.keyboard.take() {
            k.release();
            a.set_keyboard_focus(None);
            a.keyboard = Default::default();
        }
        if c.contains(wl_seat::Capability::Pointer) {
            if a.globals.pointer.is_none() {
                let p = seat.get_pointer(q, ());
                a.globals.cursor = a.globals.cursors.as_ref().map(|m| m.get_pointer(&p, q, ()));
                a.globals.pointer = Some(p);
            }
        } else {
            a.leave();
            a.dismiss.focused = None;
            if let Some(c) = a.globals.cursor.take() {
                c.destroy()
            }
            if let Some(p) = a.globals.pointer.take() {
                p.release()
            }
        }
    }
});
handler!(wl_keyboard, WlKeyboard, (), |a, k, e, _id, q| {
    if a.globals.keyboard.as_ref() != Some(k) {
        return;
    }
    use wl_keyboard::Event;
    match e {
        Event::Keymap {
            format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1),
            fd,
            size,
        } => a.keyboard.keymap(fd, size),
        Event::Keymap { .. } => a.keyboard = Default::default(),
        Event::Enter { surface, .. } => {
            let id = surface
                .data::<Id>()
                .copied()
                .filter(|id| a.surfaces.get(id).is_some_and(|s| s.wl == surface));
            a.set_keyboard_focus(id);
        }
        Event::Leave { surface, .. } => {
            if a.keyboard_focus
                .and_then(|id| a.surfaces.get(&id))
                .is_some_and(|s| s.wl == surface)
            {
                a.set_keyboard_focus(None);
            }
        }
        Event::Modifiers {
            mods_depressed,
            mods_latched,
            mods_locked,
            group,
            ..
        } => a
            .keyboard
            .modifiers(mods_depressed, mods_latched, mods_locked, group),
        Event::RepeatInfo { rate, delay } => a.keyboard.settings(rate, delay),
        Event::Key {
            key,
            state: WEnum::Value(wl_keyboard::KeyState::Released),
            ..
        } => a.keyboard.release(key),
        Event::Key {
            key,
            serial,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } if a
            .keyboard_focus
            .is_some_and(|id| id == 0 || id == WINDOWS || id >= PREVIEW) =>
        {
            if let Some(event) = a.keyboard.press(key) {
                if !matches!(a.keyboard_focus, Some(PREVIEW | WALL | WINDOWS)) {
                    a.keyboard.cancel();
                }
                if matches!(event, Key::Copy | Key::Paste) {
                    a.clipboard_key(event, serial, q);
                } else {
                    a.on_key(event);
                }
            }
        }
        _ => (),
    }
});
handler!(wl_pointer, WlPointer, (), |a, pointer, e, _id, _q| {
    if a.globals.pointer.as_ref() != Some(pointer) {
        return;
    }
    // The desktop click surface only exists while an anchored menu is open.
    if let wl_pointer::Event::Button {
        button,
        state: WEnum::Value(wl_pointer::ButtonState::Pressed),
        ..
    } = &e
    {
        if a.dismiss.focused.is_some() {
            a.dismiss_bar_menus(None);
            return;
        }
        a.dismiss_for_press(*button);
    }
    match e {
        wl_pointer::Event::Enter {
            serial,
            surface,
            surface_x,
            surface_y,
        } => {
            if let Some(output) = surface.data::<dismiss::Output>()
                && a.dismiss.matches(output.0, &surface)
            {
                a.leave();
                a.dismiss.focused = Some(output.0);
                if let Some(c) = &a.globals.cursor {
                    c.set_shape(serial, cursor::Shape::Default);
                }
                return;
            }
            a.dismiss.focused = None;
            let id = surface
                .data::<Id>()
                .copied()
                .filter(|id| a.surfaces.get(id).is_some_and(|s| s.wl == surface));
            if id.is_none() {
                return;
            }
            a.leave();
            a.focus = id;
            if let Some(c) = &a.globals.cursor {
                c.set_shape(serial, cursor::Shape::Default)
            }
            a.motion(surface_x, surface_y, false);
        }
        wl_pointer::Event::Motion {
            surface_x,
            surface_y,
            ..
        } => a.motion(surface_x, surface_y, true),
        wl_pointer::Event::Axis {
            axis: WEnum::Value(wl_pointer::Axis::VerticalScroll),
            value,
            ..
        } => a.scroll_view(value),
        wl_pointer::Event::Leave { surface, .. } => {
            if let Some(output) = surface.data::<dismiss::Output>()
                && a.dismiss.focused == Some(output.0)
                && a.dismiss.matches(output.0, &surface)
            {
                a.dismiss.focused = None;
            }
            if a.focus
                .and_then(|id| a.surfaces.get(&id))
                .is_some_and(|s| s.wl == surface)
            {
                a.leave();
            }
        }
        wl_pointer::Event::Button {
            button: 0x111,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } if a.focus == Some(0) && a.music_player.is_some() => {
            if let Some(surface) = a.surfaces.get_mut(&0) {
                let action = match surface.scene.hit(a.pointer_xy.0, a.pointer_xy.1) {
                    Some(Action::Music(action)) => Some(action),
                    _ => None,
                };
                if let Some(player) = &mut a.music_player {
                    player.right_click(
                        action,
                        surface.ui_scale.base(a.pointer_xy.0),
                        surface.ui_scale.base(a.pointer_xy.1),
                        surface.ui_scale.base(surface.height as f32),
                    );
                }
                surface.pressed = None;
                surface.frames.dirty = true;
            }
        }
        wl_pointer::Event::Button {
            button: 0x111,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } if a.bars
            && a.focus
                .is_some_and(|id| matches!(surface_kind(id), SurfaceKind::Bar)) =>
        {
            if let Some(action) = a
                .focus
                .and_then(|id| a.surfaces.get(&id))
                .and_then(|s| s.scene.hit(a.pointer_xy.0, a.pointer_xy.1))
            {
                a.bar_click(action, true)
            }
        }
        wl_pointer::Event::Button {
            button: 0x111,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } if a.focus == Some(PREVIEW + 6) => {
            if let Some(surface) = a.surfaces.get(&(PREVIEW + 6)) {
                let action = match surface.scene.hit(a.pointer_xy.0, a.pointer_xy.1) {
                    Some(Action::TrayActivate(id)) => Action::TrayContext(id),
                    _ if a.model.snapshot().live_tray.is_some() => Action::TrayMenuClose,
                    Some(Action::Menu(i)) => Action::Menu(i),
                    _ => Action::Menu(None),
                };
                a.dispatch(action);
            }
        }
        wl_pointer::Event::Button {
            button: 0x112,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } => {
            if let Some(
                Action::TrayActivate(id) | Action::TrayBarItem(id) | Action::TrayDedicated(id),
            ) = a
                .focus
                .and_then(|id| a.surfaces.get(&id))
                .and_then(|surface| surface.scene.hit(a.pointer_xy.0, a.pointer_xy.1))
            {
                a.dispatch(Action::TraySecondary(id));
            }
        }
        wl_pointer::Event::Button {
            button: 0x110,
            state: WEnum::Value(state),
            ..
        } => {
            if let Some(s) = a.focus.and_then(|id| a.surfaces.get_mut(&id)) {
                s.frames.dirty = true;
                if let Some(player) = &mut a.music_player
                    && a.focus == Some(0)
                {
                    if state == wl_pointer::ButtonState::Released && player.end_scrollbar_drag() {
                        s.pressed = None;
                        return;
                    }
                    if state == wl_pointer::ButtonState::Pressed
                        && s.scene.hit(a.pointer_xy.0, a.pointer_xy.1)
                            == Some(Action::Music(crate::music::Action::Scrollbar))
                        && player.start_scrollbar_drag(
                            s.ui_scale.base(a.pointer_xy.1),
                            s.ui_scale.base(s.width as f32),
                            s.ui_scale.base(s.height as f32),
                        )
                    {
                        s.pressed = None;
                        return;
                    }
                }
                if state == wl_pointer::ButtonState::Pressed {
                    s.nav = None;
                    s.hover = s.scene.hit(a.pointer_xy.0, a.pointer_xy.1);
                    if a.focus == Some(0)
                        && s.hover.is_none()
                        && let Some(e) = a.editor.as_mut()
                        && e.typing()
                    {
                        e.click(editor::Control::Dismiss);
                    }
                    if let Some(id @ (PREVIEW | WALL)) = a.focus
                        && a.suppress_hover[(id - PREVIEW) as usize]
                    {
                        a.suppress_hover[(id - PREVIEW) as usize] = false;
                    }
                    if a.focus == Some(WINDOWS)
                        && let Some(model) = &mut a.window_model
                    {
                        model.point_at(s.hover);
                    } else {
                        a.model.point_at(s.hover);
                    }
                    s.pressed = s.hover;
                    if let Some(
                        action @ (Action::MediaVolume(_)
                        | Action::Music(crate::music::Action::Volume(_))),
                    ) = s.pressed
                    {
                        a.dispatch(action);
                    }
                } else if let Some(action) = s.pressed.take()
                    && !matches!(
                        action,
                        Action::MediaVolume(_) | Action::Music(crate::music::Action::Volume(_))
                    )
                    && Some(action) == s.scene.hit(a.pointer_xy.0, a.pointer_xy.1)
                {
                    if a.focus == Some(WINDOWS) {
                        let (control, shift) = a.keyboard.window_click_modifiers();
                        let can_move = a
                            .window_model
                            .as_ref()
                            .is_some_and(|m| m.snapshot().window_move_destination.is_some());
                        let action = if a.keyboard_focus == Some(WINDOWS) && can_move {
                            crate::input::window_row_click(action, control, shift)
                        } else {
                            action
                        };
                        a.dispatch_window(action);
                    } else if matches!(s.role, Role::Bar(_)) {
                        a.bar_click(action, false)
                    } else {
                        let action =
                            if a.focus == Some(PREVIEW) && a.keyboard_focus == Some(PREVIEW) {
                                let (control, shift) = a.keyboard.window_click_modifiers();
                                if a.desktop_launcher.is_some() {
                                    crate::input::window_row_click(action, control, false)
                                } else if a.window_switcher.is_some()
                                    && a.model.snapshot().window_move_destination.is_some()
                                {
                                    crate::input::window_row_click(action, control, shift)
                                } else {
                                    action
                                }
                            } else {
                                action
                            };
                        a.dispatch(action);
                    }
                }
            }
        }
        _ => (),
    }
});
