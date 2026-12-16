# ============================================================
# IMPORTS
# ============================================================

#important! # important! - load Gtk4LayerShell before GTK / Wayland libraries
from ctypes import CDLL
CDLL("libgtk4-layer-shell.so")

# gi lets Python use GTK through PyGObject
import os
import gi

# pulls actual date / time info
from datetime import datetime

# tells PyGObject which GTK and Gtk4LayerShell API versions we want
gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")

# Gtk lets us make windows/widgets
# GLib gives us timers and other event-loop helpers
from gi.repository import Gtk, GLib, Gdk, Gtk4LayerShell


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

    #################################################################################
    # turns this GTK window into a layer-shell surface
    Gtk4LayerShell.init_for_window(window)

    # puts the surface on the BACKGROUND layer, underneath normal windows
    Gtk4LayerShell.set_layer(
        window,
        Gtk4LayerShell.Layer.BACKGROUND
        )

    Gtk4LayerShell.set_anchor(
        window,
        Gtk4LayerShell.Edge.TOP,
        True,
        )

    Gtk4LayerShell.set_anchor(
        window,
        Gtk4LayerShell.Edge.LEFT,
        True
        )

    Gtk4LayerShell.set_margin(
        window,
        Gtk4LayerShell.Edge.TOP,
        40
        )

    Gtk4LayerShell.set_margin(
        window,
        Gtk4LayerShell.Edge.LEFT,
        100
        )
    #################################################################################


    # gives the window a title
    window.set_title("Hyprclock")

    # default window size
    window.set_default_size(300, 100)


    # ========================================================
    # CLOCK BOX
    # ========================================================

    # makes a vertical box to hold the clock contents
    clock_box = Gtk.Box(
        orientation=Gtk.Orientation.VERTICAL,
        spacing=4
    )


    # ========================================================
    # LABELS
    # ========================================================

    # empty label that will hold the time
    time_label = Gtk.Label()

    # empty label that will hold the date
    date_label = Gtk.Label()

    # clock and date-time are just names for the time and date labels so we can set fonts and sizes later in a .css
    time_label.add_css_class("clock-time")
    date_label.add_css_class("clock-date")


    # ========================================================
    # CLOCK UPDATE FUNCTION
    # ========================================================

    def update_clock():

        # get the current date and time from the system
        now = datetime.now()

        # time format
        #
        # %-I = 12-hour clock without a leading zero
        # %M  = minutes
        # %p  = AM / PM
        #
        # example:
        # 8:15 AM
        time_text = now.strftime("%-I:%M %p")

        # date format
        #
        # %A  = full weekday name
        # %B  = full month name
        # %-d = day without a leading zero
        # %Y  = four-digit year
        #
        # example:
        # Thursday, September 3 2026
        date_text = now.strftime("%A, %B %-d %Y")

        # change the text inside the existing labels
        time_label.set_text(time_text)
        date_label.set_text(date_text)

        # returning True tells GLib to keep this timer running
        return True


    # ========================================================
    # PUT WIDGETS INTO THE WINDOW
    # ========================================================

    # put the time label inside the clock box
    clock_box.append(time_label)

    # put the date label underneath the time label
    clock_box.append(date_label)

    # make clock_box the main child of the window
    #
    # structure now looks like:
    #
    # window
    # └── clock_box
    #     ├── time_label
    #     └── date_label
    window.set_child(clock_box)


    # ========================================================
    # START THE CLOCK
    # ========================================================

    # update once immediately so the labels are not empty
    update_clock()

    # run update_clock again every 60 seconds
    #
    # this counts 60 seconds from when the program starts,
    # so it is not perfectly aligned to the start of each minute
    GLib.timeout_add_seconds(60, update_clock)


    # ========================================================
    # CLOCK BOX
    # ========================================================

    # Gtk gives us CssProvider which will allow us to import settings from a css file

    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
    os.path.expanduser("~/.config/hyprclock/style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
    Gdk.Display.get_default(),
    css_provider,
    Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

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
    application_id="hyprclock.desktop"
)

# when GTK emits the "activate" signal,
# run our on_activate function
app.connect("activate", on_activate)

# start the application / GTK event loop
app.run()
