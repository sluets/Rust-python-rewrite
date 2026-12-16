#!/usr/bin/env python3

import shlex
import subprocess
import gi
import os
import configparser

gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gdk


def on_activate(app):

    existing_window = app.get_active_window()

    if existing_window is not None:
        existing_window.present()
        return

    # -main window-
    window = Gtk.ApplicationWindow(application=app)
    window.set_title("Launcher")

    # -main layout-
    launch_box = Gtk.Box(
        orientation=Gtk.Orientation.VERTICAL,
        spacing=10
    )
    launch_box.set_valign(Gtk.Align.START)

    # FILL + hexpand lets the main box use the full width of the window.
    # Without this, the results area can shrink to the width of its contents.
    launch_box.set_halign(Gtk.Align.FILL)
    launch_box.set_hexpand(True)

    # -search entry-
    display_entry = Gtk.Entry()
    display_entry.set_size_request(700, 60)

    display_entry.set_margin_start(15)
    display_entry.set_margin_end(15)
    display_entry.set_margin_top(15)
    display_entry.set_margin_bottom(0)
    display_entry.add_css_class("display-entry")

    # -results-
    results_box = Gtk.Box(
        orientation=Gtk.Orientation.VERTICAL,
        spacing=5
    )
    results_box.add_css_class("results-window")

    results_box.set_margin_start(5)
    results_box.set_margin_end(5)
    results_box.set_margin_top(5)
    results_box.set_margin_bottom(5)

    # Allow each result row to fill the available width.
    results_box.set_hexpand(True)
    results_box.set_halign(Gtk.Align.FILL)

    results_scroll = Gtk.ScrolledWindow()
    results_scroll.set_size_request(700, 500)

    # Don't let the natural width of the child determine
    # how wide the ScrolledWindow wants to become.
    results_scroll.set_propagate_natural_width(False)

    results_scroll.set_policy(
        Gtk.PolicyType.NEVER,
        Gtk.PolicyType.AUTOMATIC
    )

    results_scroll.set_margin_start(15)
    results_scroll.set_margin_end(15)
    results_scroll.set_margin_top(0)
    results_scroll.set_margin_bottom(15)

    results_scroll.set_child(results_box)
    results_scroll.add_css_class("scroll-window")

    # Stores references to the result buttons currently on screen.
    #
    # Example:
    # result_buttons[0] = first visible app
    # result_buttons[1] = second visible app
    # result_buttons[2] = third visible app
    #
    # This lets keyboard navigation refer to the buttons by index.
    result_buttons = []

    # Index of the currently selected result.
    # Python lists start at 0, so 0 = first result.
    selected_index = 0


    def load_apps():

        # apps will contain dictionaries like:
        #
        # {
        #     "name": "Firefox",
        #     "exec": "firefox %u"
        # }
        apps = []

        # A set stores unique values.
        # We use this to prevent duplicate application names.
        seen_names = set()

        app_folders = [
            "/usr/share/applications",
            os.path.expanduser("~/.local/share/applications")
        ]

        for folder in app_folders:

            if not os.path.exists(folder):
                continue

            for filename in os.listdir(folder):

                # Ignore everything that isn't a .desktop file.
                if not filename.endswith(".desktop"):
                    continue

                filepath = os.path.join(folder, filename)

                # ConfigParser can read the key=value format used
                # by .desktop files.
                #
                # interpolation=None prevents ConfigParser from trying
                # to interpret % characters itself.
                config = configparser.ConfigParser(interpolation=None)

                try:
                    config.read(filepath)

                    # .desktop files have a [Desktop Entry] section.
                    desktop_entry = config["Desktop Entry"]

                    app_name = desktop_entry.get("Name")
                    exec_command = desktop_entry.get("Exec")

                    if app_name and exec_command:

                        # Lowercase lets "Firefox" and "firefox"
                        # count as the same name.
                        name_key = app_name.lower()

                        if name_key in seen_names:
                            continue

                        seen_names.add(name_key)

                        apps.append({
                            "name": app_name,
                            "exec": exec_command
                        })

                # A broken/unusual .desktop file should not kill
                # the entire launcher. Just skip it.
                except:
                    continue

        return apps


    # load_apps() returns the completed list.
    # We only need to scan the .desktop files once when launching.
    apps = load_apps()


    def launch_app(button, exec_command):

        # A .desktop Exec line is a string such as:
        #
        # firefox %u
        #
        # shlex.split() turns it into:
        #
        # ["firefox", "%u"]
        command_parts = shlex.split(exec_command)

        # Desktop files can contain placeholders such as:
        #
        # %u  %U  %f  %F
        #
        # We aren't providing files/URLs here, so remove them.
        command_parts = [
            part for part in command_parts
            if not part.startswith("%")
        ]

        subprocess.Popen(command_parts)

        # Once an app launches, close the launcher.
        window.close()


    def update_selection(new_index):

        # selected_index belongs to on_activate(), not this function.
        #
        # nonlocal lets this function MODIFY that existing variable
        # instead of creating a new local selected_index.
        nonlocal selected_index

        if not result_buttons:
            selected_index = 0
            return

        # Keep the requested index inside the valid list range.
        #
        # If we have 5 buttons:
        #
        # lowest valid index  = 0
        # highest valid index = 4
        #
        # max() prevents going below 0.
        # min() prevents going past the last button.
        selected_index = max(
            0,
            min(new_index, len(result_buttons) - 1)
        )

        # enumerate() gives us BOTH:
        #
        # index
        # result_button
        #
        # while looping through the list.
        for index, result_button in enumerate(result_buttons):

            if index == selected_index:
                result_button.add_css_class("selected")

            else:
                result_button.remove_css_class("selected")

        # Get the actual GTK button represented by selected_index.
        selected_button = result_buttons[selected_index]

        # get_allocation() gives us the widget's current size
        # and position inside its parent.
        button_y = selected_button.get_allocation().y
        button_height = selected_button.get_allocation().height

        # Gtk.ScrolledWindow uses an Adjustment object to represent
        # its current vertical scroll position.
        scroll_adjustment = results_scroll.get_vadjustment()

        # Current top edge of the visible scroll area.
        visible_top = scroll_adjustment.get_value()

        # page_size = height of the visible portion of the list.
        visible_bottom = (
            visible_top
            + scroll_adjustment.get_page_size()
        )

        # Leave a little breathing room below a selected result.
        scroll_padding = 10

        # If selection moved above what we can currently see,
        # scroll upward until that button is visible.
        if button_y < visible_top:
            scroll_adjustment.set_value(button_y)

        # If the bottom of the selected button has moved below
        # the visible area, scroll downward.
        elif button_y + button_height > visible_bottom:
            scroll_adjustment.set_value(
                button_y
                + button_height
                - scroll_adjustment.get_page_size()
                + scroll_padding
            )


    def update_results(entry):

        # Get whatever is currently typed in Gtk.Entry
        # and make it lowercase for case-insensitive searching.
        search_text = entry.get_text().lower()

        # Every time the search changes, we rebuild the visible list.
        #
        # Start with the first child in results_box.
        child = results_box.get_first_child()

        # GTK doesn't give Gtk.Box a simple "remove everything" here,
        # so walk through each child and remove it.
        while child:

            # Save the next child BEFORE removing the current one.
            next_child = child.get_next_sibling()

            results_box.remove(child)

            child = next_child

        # The GTK buttons are gone, so clear our Python references
        # to those old buttons too.
        result_buttons.clear()


        def on_result_hover(controller, x, y, button_index):

            # Mouse movement over a result makes that button
            # the selected result.
            #
            # We use "motion", not "enter", so a stationary mouse
            # doesn't fight keyboard scrolling when rows move beneath it.
            update_selection(button_index)


        # Go through every application we discovered earlier.
        for app_info in apps:

            app_name = app_info["name"]

            # "fire" in "firefox" -> True
            if search_text in app_name.lower():

                result_button = Gtk.Button(label=app_name)
                result_button.add_css_class("result-button")

                # Make every result row fill the results area,
                # regardless of how short the app name is.
                result_button.set_hexpand(True)
                result_button.set_halign(Gtk.Align.FILL)

                # Gtk.Button contains a Gtk.Label as its child.
                # xalign 0.0 = left aligned.
                result_label = result_button.get_child()
                result_label.set_xalign(0.0)

                # Clicking the result passes its Exec command
                # into launch_app().
                result_button.connect(
                    "clicked",
                    launch_app,
                    app_info["exec"]
                )

                # Before adding the button to result_buttons,
                # len(result_buttons) is the index it is ABOUT to get.
                #
                # Example:
                # 0 buttons currently -> new button gets index 0
                # 1 button currently  -> new button gets index 1
                button_index = len(result_buttons)

                # EventControllerMotion watches mouse movement
                # over this specific result button.
                motion_controller = Gtk.EventControllerMotion()

                # Besides GTK's normal controller/x/y arguments,
                # we pass button_index into our callback ourselves.
                motion_controller.connect(
                    "motion",
                    on_result_hover,
                    button_index
                )

                result_button.add_controller(
                    motion_controller
                )

                # Keep a Python reference to the button for
                # keyboard navigation.
                result_buttons.append(result_button)

                # Actually display the button in the GTK results box.
                results_box.append(result_button)

        # Every time the search changes, result 0 becomes selected.
        if result_buttons:
            update_selection(0)


    # "changed" fires every time the text in Gtk.Entry changes.
    display_entry.connect(
        "changed",
        update_results
    )


    # EventControllerKey lets us react to keyboard input.
    key_controller = Gtk.EventControllerKey()

    # CAPTURE means this controller sees the key BEFORE
    # the focused Gtk.Entry normally handles it.
    #
    # This lets us intercept Up/Down/Enter/Escape while
    # ordinary letters are still allowed through to Gtk.Entry.
    key_controller.set_propagation_phase(
        Gtk.PropagationPhase.CAPTURE
    )

    window.add_controller(key_controller)

    # Populate the result list once before the user has typed anything.
    update_results(display_entry)


    def on_key_pressed(controller, keyval, keycode, state):

        # Escape closes the launcher.
        if keyval == Gdk.KEY_Escape:
            window.close()

            # True = we handled this key.
            # Don't pass it farther through GTK.
            return True

        # There are several possible Enter key values,
        # including the main Enter and keypad Enter.
        if keyval in (
            Gdk.KEY_Return,
            Gdk.KEY_KP_Enter,
            Gdk.KEY_ISO_Enter
        ):

            if result_buttons:

                # Instead of writing another launching system,
                # pretend the selected button was clicked.
                #
                # That reuses its existing "clicked" -> launch_app()
                # connection.
                result_buttons[selected_index].emit("clicked")

            return True

        if keyval == Gdk.KEY_Down:

            # Ask for the next index.
            # update_selection() prevents us going past the last item.
            update_selection(selected_index + 1)
            return True

        if keyval == Gdk.KEY_Up:

            # Ask for the previous index.
            # update_selection() prevents us going below 0.
            update_selection(selected_index - 1)
            return True

        # False = we didn't handle this key.
        #
        # Normal letters, Backspace, etc. continue to Gtk.Entry.
        return False


    # Whenever the key controller emits "key-pressed",
    # run on_key_pressed().
    key_controller.connect(
        "key-pressed",
        on_key_pressed
    )


    # -load CSS-
    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
        os.path.expanduser("~/.config/hyprlauncher/style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(),
        css_provider,
        Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

    launch_box.append(display_entry)
    launch_box.append(results_scroll)

    window.set_child(launch_box)
    window.present()


# -Application-

app = Gtk.Application(
    application_id="launch.desktop"
)

app.connect(
    "activate",
    on_activate
)

app.run()
