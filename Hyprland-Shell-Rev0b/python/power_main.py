#!/usr/bin/env python3

# ============================================================
# IMPORTS
# ============================================================

# gi lets Python use GTK through PyGObject
import os
import gi
import subprocess

# tells PyGObject which GTK API versions we want
gi.require_version("Gtk", "4.0")

# Gtk lets us make windows/widgets
# Gdk gives us display / key input related GTK stuff
from gi.repository import Gtk, Gdk

# ============================================================
# APPLICATION WINDOW
# ============================================================

# this function runs when GTK activates the application
def on_activate(app):

    existing_window = app.get_active_window()

    if existing_window is not None:
        existing_window.present()
        return


    # makes a window for the app
    window = Gtk.ApplicationWindow(application=app)

    # gives the window a title
    window.set_title("Hyprpower")

    # default window size
    window.set_default_size(820, 300)


    # ========================================================
    # POWER BOX
    # ========================================================

    # makes a horizontal box to hold the windows contents
    power_box = Gtk.Box(
        orientation=Gtk.Orientation.HORIZONTAL,
        spacing=10
    )

    # horizontal and vertical alignment of the buttons inside the window -both centered
    power_box.set_valign(Gtk.Align.CENTER)
    power_box.set_halign(Gtk.Align.CENTER)

    # makes a button
    shutdown_button = Gtk.Button()

    shutdown_button.set_size_request(250, 250)

    shutdown_button.add_css_class("button")

    # loading an image we want to display in the button
    shutdown_icon = Gtk.Image.new_from_file(
        os.path.expanduser("~/.config/hyprpower/shutdown-black.svg"))

    # telling the shutdown button to put the icon inside of it
    shutdown_button.set_child(shutdown_icon)

    # image size in pixels
    shutdown_icon.set_pixel_size(220)

    # defines what happens when a button is clicked -----------------
    def shutdown_clicked(button):
        subprocess.run(["systemctl", "poweroff"])

    #connects that buttons clicked signal to the function listed above
    shutdown_button.connect(
        "clicked",
        shutdown_clicked
        )
    #-------------------------------------------------------------

    reboot_button = Gtk.Button()

    reboot_button.set_size_request(250, 250)

    reboot_button.add_css_class("button")

    reboot_icon = Gtk.Image.new_from_file(
        os.path.expanduser("~/.config/hyprpower/restart-black.svg"))

    reboot_button.set_child(reboot_icon)

    reboot_icon.set_pixel_size(220)

    def reboot_clicked(button):
        subprocess.run(["systemctl", "reboot"])

    reboot_button.connect(
        "clicked",
        reboot_clicked
        )

    restart_hyprland_button = Gtk.Button()

    restart_hyprland_button.set_size_request(250, 250)

    restart_hyprland_button.add_css_class("button")

    restart_hyprland_icon = Gtk.Image.new_from_file(
        os.path.expanduser("~/.config/hyprpower/restarthyprland-black.svg"))

    restart_hyprland_button.set_child(restart_hyprland_icon)

    restart_hyprland_icon.set_pixel_size(220)

    def restart_hyprland_clicked(button):
        subprocess.run(["hyprshutdown"])

    restart_hyprland_button.connect(
        "clicked",
        restart_hyprland_clicked
        )

    #puts the defined button "shutdown_button" in the window "power_box"
    power_box.append(shutdown_button)

    power_box.append(reboot_button)

    power_box.append(restart_hyprland_button)

    # make power_box the main child of the window
    #
    # structure now looks like:
    #
    #window
    #└── power_box
    #   ├── shutdown_button
    #   ├── reboot_button
    #   |── restart_hyprland_button
    window.set_child(power_box)


    # Gtk gives us CssProvider which will allow us to import settings from a css file

    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
        os.path.expanduser("~/.config/hyprpower/style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(),
        css_provider,
        Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

    ##########################################################################################
    # this block will register a key input - esc - in this case, and then run "window.close()"
    ##########################################################################################

    key_controller = Gtk.EventControllerKey()

    def key_pressed(controller, keyval, keycode, state):
        if keyval == Gdk.KEY_Escape:
            window.close()
            return True

        return False

    key_controller.connect(
        "key-pressed",
        key_pressed
    )

    window.add_controller(key_controller)


    # ========================================================
    # SHOW THE WINDOW
    # ========================================================

    # display the window


    window.present()
# ============================================================
# START THE GTK APPLICATION
# ============================================================

# create the GTK application itself
app = Gtk.Application(
    application_id="hyprpower.desktop"
)

# when GTK emits the "activate" signal,
# run our on_activate function
app.connect("activate", on_activate)

# start the application / GTK event loop
app.run()
