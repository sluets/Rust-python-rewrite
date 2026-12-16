#!/usr/bin/env python3


# =============================================================================
# IMPORTS
# =============================================================================




import os

os.environ["GSK_RENDERER"] = "cairo"
os.environ["GDK_DISABLE"] = "gl,vulkan"

# gtk4-layer-shell needs to be loaded before importing gi.
from ctypes import CDLL
CDLL("libgtk4-layer-shell.so")

import gi
import json
import subprocess
import socket
import threading

gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")

from gi.repository import Gtk, GLib, Gdk
from gi.repository import Gtk4LayerShell
from datetime import datetime

import mpris



# =============================================================================
# APPLICATION STARTUP
# =============================================================================

def on_activate(app):

    existing_window = app.get_active_window()

    if existing_window is not None:
        existing_window.present()
        return

    control_socket_path = "/tmp/hyprbar-control.sock"

    app.hold() #will keep the program alive even with zero monitors

    workspace_boxes=[]

    bar_windows = {} #a dictionary that will keep track of which monitor has a bar

    monitor_sync_source = None #delay when monitors are changing state -on/off

    def listen_bar_commands():

        if os.path.exists(control_socket_path):
            os.remove(control_socket_path)

        control_socket = socket.socket(
            socket.AF_UNIX,
            socket.SOCK_STREAM
        )

        control_socket.bind(control_socket_path)
        control_socket.listen()

        while True:

            connection, _ = control_socket.accept()

            command = connection.recv(1024).decode().strip()

            if command == "toggle":
                GLib.idle_add(toggle_focused_bar)

            connection.close()

    def update_workspaces():

        result  = subprocess.run(
            [
                "hyprctl",
                "--batch",
                "j/workspaces ; j/monitors"
            ],
            capture_output=True,
            text=True
        )

        batch_output = result.stdout.split("\n\n")

        workspaces = json.loads(batch_output[0])
        monitors = json.loads(batch_output[1])

        for workspace_info in workspace_boxes:
            update_workspace_box(
                workspace_info["box"],
                workspace_info["monitor"],
                workspaces,
                monitors
            )

    # =========================================================================
    # WORKSPACE UPDATE
    # =========================================================================

    def update_workspace_box(
        workspace_box,
        monitor_name,
        workspaces,
        monitors
    ):

        # ---------------------------------------------------------------------
        # Remove old workspace buttons
        # ---------------------------------------------------------------------

        # get_first_child() gives us the first widget inside workspace_box.
        child = workspace_box.get_first_child()

        # Walk through every child widget and remove it.
        while child:

            # Save the next child before removing the current one.
            next_child = child.get_next_sibling()

            workspace_box.remove(child)

            child = next_child

        for monitor_info in monitors:

            if monitor_info["focused"]:
                active_id = monitor_info["activeWorkspace"]["id"]
                break

        workspaces.sort(key=lambda workspace: workspace["id"])


        # ---------------------------------------------------------------------
        # Build workspace buttons
        # ---------------------------------------------------------------------

        # Loop through every workspace dictionary returned by Hyprland.
        for workspace in workspaces:

            # Get this workspace's numeric ID from its dictionary.
            workspace_id = workspace["id"]

            if workspace_id == active_id:
                button_text = f"[{workspace_id}]"
            else:
                button_text = str(workspace_id)

            workspace_button = Gtk.Button(
                label=button_text
            )

            workspace_button.set_size_request(1, 1)
            workspace_button.add_css_class("workspaces")

            if workspace_id == active_id:
                workspace_button.add_css_class("active-workspace")

            workspace_box.append(workspace_button)



    def build_bar(monitor):

        # =========================================================================
        # MAIN WINDOW / LAYER SHELL
        # =========================================================================


        window = Gtk.ApplicationWindow(application=app)
        window.set_title("topbar")

        # -1 lets layer-shell determine the width because the window is anchored
        # to both the left and right edges.
        # window.set_default_size(-1, 32)
        bar_size_lock = Gtk.Box()
        bar_size_lock.set_size_request(-1, 30)

        bar_overlay = Gtk.Overlay()
        bar_overlay.set_child(bar_size_lock)
        bar_overlay.add_css_class("bar-frame")


    # Convert the normal GTK window into a layer-shell surface.
        Gtk4LayerShell.init_for_window(window)

        Gtk4LayerShell.set_monitor(
            window,
            monitor
        )

        Gtk4LayerShell.set_anchor(
            window,
            Gtk4LayerShell.Edge.TOP,
            True
        )

        Gtk4LayerShell.set_anchor(
            window,
            Gtk4LayerShell.Edge.LEFT,
            True
        )

        Gtk4LayerShell.set_anchor(
            window,
            Gtk4LayerShell.Edge.RIGHT,
            True
        )

        # Margins create the visible gaps around the bar.
        Gtk4LayerShell.set_margin(
            window,
            Gtk4LayerShell.Edge.TOP,
            8
        )

        Gtk4LayerShell.set_margin(
            window,
            Gtk4LayerShell.Edge.LEFT,
            8
        )

        Gtk4LayerShell.set_margin(
            window,
            Gtk4LayerShell.Edge.RIGHT,
            8
        )

        # Reserve space so normal tiled windows do not overlap the bar.
        Gtk4LayerShell.auto_exclusive_zone_enable(window)

#---------mpris test
        #print(mpris.now_playing())
#-----------------------
        mpris_label = mpris.mpris_playing()

        # =========================================================================
        # MAIN BAR LAYOUT
        # =========================================================================

        top_bar = Gtk.Box(
            orientation=Gtk.Orientation.HORIZONTAL,
            spacing=10
        )
        top_bar.add_css_class("top-bar")

        bar_overlay.add_overlay(top_bar)
        bar_overlay.set_clip_overlay(top_bar, True)
        top_bar.set_valign(Gtk.Align.CENTER)

        # =========================================================================
        # CLOCK / DATE
        # =========================================================================

        clock_box = Gtk.Box(
            orientation=Gtk.Orientation.HORIZONTAL,
            spacing=10
        )

        clock_box.set_margin_end(15)

        time_label = Gtk.Label()
        date_label = Gtk.Label()

        time_label.add_css_class("clock-time")
        date_label.add_css_class("clock-date")

        def update_clock():

            now = datetime.now()

            time_text = now.strftime("%-I:%M %p")
            date_text = now.strftime("%-m/%d/%Y")

            time_label.set_text(time_text)
            date_label.set_text(date_text)

            # Returning True keeps the GLib timer running.
            return True

        clock_box.append(date_label)
        clock_box.append(time_label)

        update_clock()

        clock_timer_id = GLib.timeout_add_seconds(
            60,
            update_clock
        )


        # =========================================================================
        # SPACER
        # =========================================================================

        # Expands to fill unused horizontal space, pushing later widgets right.
        spacer = Gtk.Box()
        spacer.set_hexpand(True)


        # =========================================================================
        # WORKSPACE BOX
        # =========================================================================

        workspace_box = Gtk.Box(
            orientation=Gtk.Orientation.HORIZONTAL,
            spacing=0
        )

        workspace_box.set_margin_start(15)

        workspace_boxes.append(
            {
                "box": workspace_box,
                "monitor": monitor.get_connector()
            }
        )

        # Build the workspace display once when the bar starts.
        update_workspaces()




        # =========================================================================
        # SYSTEM BUTTONS
        # =========================================================================

        def button_hover_enter(controller, x, y, button):
            current_text = button.get_label()
            button.set_label(f"[{current_text}]")

        def button_hover_leave(controller, button):
            current_text = button.get_label()
            button.set_label(current_text.strip("[]"))

        def add_hover_brackets(button):
            controller = Gtk.EventControllerMotion()
            controller.connect("enter", button_hover_enter, button)
            controller.connect("leave", button_hover_leave, button)
            button.add_controller(controller)

        system_buttons = Gtk.Box(
            orientation=Gtk.Orientation.HORIZONTAL,
            spacing=0
            )

        wifi_button = Gtk.Button(label="󰘊")
        bluetooth_button = Gtk.Button(label="󰂯")
        volume_button = Gtk.Button(label="󰕾")

        add_hover_brackets(wifi_button)
        add_hover_brackets(bluetooth_button)
        add_hover_brackets(volume_button)

        wifi_button.add_css_class("wifi-button")
        bluetooth_button.add_css_class("bluetooth-button")
        volume_button.add_css_class("volume-button")

        def open_wifi(button):
            subprocess.Popen(["kitty", "-e", "nmtui"])

        def open_bluetooth(button):
            subprocess.Popen(["blueman-manager"])

        def open_volume(button):
            subprocess.Popen(["pavucontrol"])

        wifi_button.connect("clicked", open_wifi)
        bluetooth_button.connect("clicked", open_bluetooth)
        volume_button.connect("clicked", open_volume)

        system_buttons.append(wifi_button)
        system_buttons.append(bluetooth_button)
        system_buttons.append(volume_button)

        # -need to add mic mute toggle later -wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle


        # =========================================================================
        # BUILD BAR
        # =========================================================================



        top_bar.append(workspace_box)
        top_bar.append(mpris_label)
        top_bar.append(spacer)
        top_bar.append(system_buttons)
        top_bar.append(clock_box)

        window.set_child(bar_overlay)

        # =========================================================================
        # SHOW WINDOW
        # =========================================================================

        window.present()

        return window, clock_timer_id, workspace_box, mpris_label

    # =========================================================================
    # builds a bar and remembers it
    # =========================================================================

    def create_bar(connector, monitor):

        if connector in bar_windows:
            return

        window, clock_timer_id, workspace_box, mpris_label = build_bar(monitor)

        bar_windows[connector] = {
            "window": window,
            "clock_timer_id": clock_timer_id,
            "workspace_box": workspace_box,
            "mpris_label": mpris_label,
            "monitor": monitor,
            "hidden": False
        }

    # =========================================================================
    # remove a bar and forget it
    # =========================================================================

    def remove_bar(connector):

        bar_info = bar_windows.pop(connector, None)

        if bar_info is None:
            return

        workspace_box = bar_info["workspace_box"]

        for workspace_info in workspace_boxes:

            if workspace_info["box"] is workspace_box:
                workspace_boxes.remove(workspace_info)
                break

        mpris.remove_mpris_label(bar_info["mpris_label"])

        GLib.source_remove(bar_info["clock_timer_id"])

        #print("Clock timer removed:", bar_info["clock_timer_id"])

        #print("MPRIS labels remaining:", len(mpris.mpris_labels))



        bar_info["window"].close()
    # =========================================================================
    #  MAKES A MONITOR DICTONARY KEYED BY CONNECTOR NAME
    # =========================================================================

    display = Gdk.Display.get_default()
    monitors = display.get_monitors()

    def get_gdk_monitors():

        gdk_monitors = {}

        for monitor_number in range(monitors.get_n_items()):
            monitor = monitors.get_item(monitor_number)

            if monitor is None:
                continue

            connector = monitor.get_connector()

            if connector:
                gdk_monitors[connector] = monitor

        return gdk_monitors

    # =========================================================================
    # gets actual monitor data from hyprland
    # =========================================================================

    def get_hyprland_monitor_name():

        result  = subprocess.run(
            ["hyprctl", "monitors", "-j"],
            capture_output=True,
            text=True
        )

        if result.returncode != 0:
            return set()

        monitor_data = json.loads(result.stdout)

        monitor_names = set()

        for monitor_info in monitor_data:

            monitor_name = monitor_info["name"]

            monitor_names.add(monitor_name)

        return monitor_names


    # =========================================================================
    # compares outputs seen by hyprland and gdk to make sure they both agree
    # =========================================================================

    def sync_bars():

        hyprland_monitors = get_hyprland_monitor_name()
        gdk_monitors = get_gdk_monitors()

        active_connectors = hyprland_monitors.intersection(gdk_monitors)

        for connector in list(bar_windows):

            if connector not in active_connectors:
                remove_bar(connector)

        for connector in active_connectors:

            monitor = gdk_monitors[connector]

            if connector in bar_windows:

                old_monitor = bar_windows[connector]["monitor"]

                if old_monitor is monitor:
                    continue

                remove_bar(connector)

            create_bar(
                connector,
                monitor
            )

    def toggle_focused_bar():

        result = subprocess.run(
            ["hyprctl", "monitors", "-j"],
            capture_output=True,
            text=True
        )

        monitors = json.loads(result.stdout)

        connector = None

        for monitor_info in monitors:

            if monitor_info["focused"]:
                connector = monitor_info["name"]
                break

        if connector is None:
            return

        if connector not in bar_windows:
            return

        bar_info = bar_windows[connector]

        if bar_info["hidden"]:
            bar_info["window"].present()
            bar_info["hidden"] = False

        else:
            bar_info["window"].set_visible(False)
            bar_info["hidden"] = True


    def run_monitor_sync():

        nonlocal monitor_sync_source

        monitor_sync_source = None

        sync_bars()

        return False

    def monitor_list_changed(monitors, position, removed, added):

        nonlocal monitor_sync_source

        if monitor_sync_source is not None:
            GLib.source_remove(monitor_sync_source)

        monitor_sync_source = GLib.timeout_add(
            750,
            run_monitor_sync
        )

    monitors.connect(
        "items-changed",
        monitor_list_changed
    )

    sync_bars()

    # =========================================================================
    # CSS
    # =========================================================================

    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
        os.path.expanduser("~/.config/hyprbar-building/bar-style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(),
        css_provider,
        Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

    # =========================================================================
    # HYPRLAND EVENT SOCKET
    # =========================================================================

    def listen_hyprland():

        # Hyprland stores its IPC sockets inside the current runtime directory
        # and instance-specific folder.
        runtime_dir = os.environ["XDG_RUNTIME_DIR"]
        hypr_signature = os.environ["HYPRLAND_INSTANCE_SIGNATURE"]

        socket_path = (
            f"{runtime_dir}/hypr/"
            f"{hypr_signature}/.socket2.sock"
        )


        # Create a local Unix stream socket.
        #
        # AF_UNIX      = local machine socket
        # SOCK_STREAM  = continuous stream of data
        hypr_socket = socket.socket(
            socket.AF_UNIX,
            socket.SOCK_STREAM
        )

        hypr_socket.connect(socket_path)


        # Keep listening for Hyprland events for as long as the bar is running.
        while True:

            # recv() gives us bytes from the socket.
            # decode() converts those bytes into a normal Python string.
            event = hypr_socket.recv(4096).decode()

            #print(repr(event))

            # Only refresh the workspace display when an event happens that
            # could change workspace state.
            if (
                "workspace>>" in event
                or "workspacev2>>" in event
                or "focusedmon>>" in event
                or "focusedmonv2>>" in event
                or "openwindow>>" in event
                or "closewindow>>" in event
                or "movewindow>>" in event
                or "activewindow>>" in event
                or "createworkspace" in event
                or "destroyworkspace" in event
            ):

                # The socket listener runs on a background thread.
                # GTK widgets should be updated from GTK's main thread, so
                # idle_add() asks GTK to run update_workspaces() safely.
                GLib.idle_add(update_workspaces)

                # Temporary debug output so we can see Hyprland events.
                #print(event)

    # =========================================================================
    # HYPRLAND LISTENER THREAD
    # =========================================================================

    # The Hyprland socket listener waits forever for events.
    # Running it in another thread prevents it from blocking GTK's main loop.
    hypr_thread = threading.Thread(
        target=listen_hyprland,
        daemon=True
    )

    hypr_thread.start()


    control_thread = threading.Thread(
        target=listen_bar_commands,
        daemon=True
    )

    control_thread.start()

# =============================================================================
# APPLICATION
# =============================================================================

app = Gtk.Application(
    application_id="top_bar.desktop"
)

app.connect(
    "activate",
    on_activate
)

app.run()
