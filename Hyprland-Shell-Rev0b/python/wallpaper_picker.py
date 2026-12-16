#!/usr/bin/env python3

import gi
import subprocess
import os
import json

gi.require_version("Gtk", "4.0")

from gi.repository import Gtk, Gdk, GdkPixbuf

APP_ID = "WallpaperPick.desktop"

def on_activate(app):

    def move_existing_window_to_current_workspace():

        current_id = None

        current_client  = subprocess.run(
            [
                "hyprctl",
                "clients",
                "-j"
            ],
            capture_output=True,
            text=True
            )

        clients = json.loads(current_client.stdout)

        for client in clients:
            if client["class"] == APP_ID:
                current_id = client["workspace"]["id"]
                break #looking through json - it finds what i asked and stops there, continues with the program

        if current_id is None:
            return # stops the program if -current_id- is none - in this case the program isnt running

        active_workspace = subprocess.run(
            [
                "hyprctl",
                "activeworkspace",
                "-j"
            ],
            capture_output=True,
            text=True
            )
        aworkspace = json.loads(active_workspace.stdout)

        move_command = (
        f'hl.dsp.window.move({{ workspace = "{aworkspace["id"]}", '
        f'window = "class:{APP_ID}" }})'
        )

        if current_id != aworkspace["id"]:

            subprocess.run(
            ["hyprctl",
                "dispatch",
                move_command,
                ]
            )


    existing_window = app.get_active_window()

    if existing_window is not None:
        move_existing_window_to_current_workspace()
        existing_window.present()
        return

    # --------------------------------------------------------
    # Input state
    # --------------------------------------------------------

    # True when the keyboard was the most recently used input.
    # Mouse movement switches this back to False.
    keyboard_active = False

    # Stores the mouse position from the previous motion event.
    # Used to distinguish real mouse movement from GTK motion
    # events caused by the grid scrolling under a stationary mouse.
    previous_mouse_position = None

    # --------------------------------------------------------
    # Wallpaper directories
    # --------------------------------------------------------

    wallpaper_dir = os.path.expanduser("~/Pictures/Wallpapers")
    thumbs_dir = os.path.expanduser("~/Pictures/Wallpapers/Thumbs")

    thumbs_files = os.listdir(thumbs_dir)

    # --------------------------------------------------------
    # Main window
    # --------------------------------------------------------

    window = Gtk.ApplicationWindow(application=app)
    window.set_title("wallpaper_picker")

    wallpaper_picker = Gtk.Box(
        orientation=Gtk.Orientation.VERTICAL,
        spacing=10
    )
    wallpaper_picker.add_css_class("wallpaper-window")

    wallpaper_picker.set_valign(Gtk.Align.START)
    wallpaper_picker.set_halign(Gtk.Align.FILL)
    wallpaper_picker.set_hexpand(True)

    # --------------------------------------------------------
    # Preview area
    # --------------------------------------------------------

    preview_box = Gtk.Box(
        orientation=Gtk.Orientation.VERTICAL,
        spacing=10,
    )

    preview_box.set_valign(Gtk.Align.START)
    preview_box.set_halign(Gtk.Align.START)

    thumbnail_scroll = Gtk.ScrolledWindow()
    thumbnail_scroll.set_size_request(860, 680)
    thumbnail_scroll.add_css_class("thumbnail-window")
    thumbnail_scroll.set_child(preview_box)

    wallpaper_preview = Gtk.Grid()
    wallpaper_preview.set_row_spacing(4)
    wallpaper_preview.set_column_spacing(4)

    # --------------------------------------------------------
    # Set wallpaper
    # --------------------------------------------------------

    def set_wallpaper(button, full_path):

        subprocess.Popen([
            "awww",
            "img",
            "--transition-type", "random",
            "--transition-duration", "2",
            "--transition-fps", "60",
            full_path
        ])

    # --------------------------------------------------------
    # Keyboard controller
    # --------------------------------------------------------

    # Capture keyboard input at the window level.
    key_controller = Gtk.EventControllerKey()

    key_controller.set_propagation_phase(
        Gtk.PropagationPhase.CAPTURE
    )

    window.add_controller(key_controller)

    # --------------------------------------------------------
    # Build thumbnail grid
    # --------------------------------------------------------

    for index, thumb_file in enumerate(thumbs_files):

        wallpaper_path = os.path.join(
            wallpaper_dir,
            thumb_file
        )

        thumbs_path = os.path.join(
            thumbs_dir,
            thumb_file
        )

        # GdkPixbuf is used here because Gtk.Picture loading had
        # problems displaying some WebP thumbnail files.
        pixbuf = GdkPixbuf.Pixbuf.new_from_file(thumbs_path)
        texture = Gdk.Texture.new_for_pixbuf(pixbuf)

        picture = Gtk.Picture.new_for_paintable(texture)
        picture.set_content_fit(Gtk.ContentFit.COVER)
        picture.set_size_request(150, 100)

        button = Gtk.Button()
        button.set_size_request(150, 100)
        button.add_css_class("preview_button")
        button.set_child(picture)

        # ----------------------------------------------------
        # Mouse focus for this thumbnail
        # ----------------------------------------------------

        # Each thumbnail gets its own motion controller.
        # When the mouse enters a thumbnail, give that button
        # keyboard focus only if the mouse currently owns input.
        motion_controller = Gtk.EventControllerMotion()

        def focus(controller, x, y, button):

            if not keyboard_active:
                button.grab_focus()

        motion_controller.connect(
            "enter",
            focus,
            button
        )

        button.add_controller(
            motion_controller
        )

        # ----------------------------------------------------
        # Grid position
        # ----------------------------------------------------

        # Four thumbnails per row.
        column = index % 5
        row = index // 5

        wallpaper_preview.attach(
            button,
            column,
            row,
            1,
            1
        )

        # Pass this button's full wallpaper path to the callback.
        button.connect(
            "clicked",
            set_wallpaper,
            wallpaper_path
        )

    # --------------------------------------------------------
    # Detect real mouse movement
    # --------------------------------------------------------

    # GTK can emit motion events when the ScrolledWindow moves
    # widgets underneath a stationary mouse pointer.
    #
    # Because of that, a motion event by itself does not prove
    # that the physical mouse moved.
    mouse_move = Gtk.EventControllerMotion()

    window.add_controller(
        mouse_move
    )

    def on_mouse_move(controller, x, y):

        nonlocal previous_mouse_position
        nonlocal keyboard_active

        # Get the underlying GDK event and its position relative
        # to the window surface.
        event = controller.get_current_event()
        current_mouse_position = event.get_position()

        # If the surface position actually changed, the physical
        # mouse moved. Give mouse input control again and remember
        # the new position for the next comparison.
        if previous_mouse_position != current_mouse_position:
            keyboard_active = False
            previous_mouse_position = current_mouse_position

    mouse_move.connect(
        "motion",
        on_mouse_move
    )

    # --------------------------------------------------------
    # Keyboard input
    # --------------------------------------------------------

    def on_keypress(controller, keyval, keycode, state):

        nonlocal keyboard_active

        # Any key press gives input control to the keyboard.
        # Thumbnail "enter" events will no longer steal focus
        # while the grid scrolls underneath the mouse pointer.
        keyboard_active = True

        if keyval == Gdk.KEY_Escape:
            window.close()
            return True

        # Other keys continue through GTK normally.
        return False

    key_controller.connect(
        "key-pressed",
        on_keypress
    )

    # --------------------------------------------------------
    # Load CSS
    # --------------------------------------------------------

    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
        os.path.expanduser("~/.config/wallpick/style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(),
        css_provider,
        Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

    # --------------------------------------------------------
    # Assemble window
    # --------------------------------------------------------

    preview_box.append(wallpaper_preview)
    wallpaper_picker.append(thumbnail_scroll)

    window.set_child(wallpaper_picker)
    window.present()


# ------------------------------------------------------------
# Application
# ------------------------------------------------------------

app = Gtk.Application(
    application_id=APP_ID
)

app.connect(
    "activate",
    on_activate
)

app.run()
