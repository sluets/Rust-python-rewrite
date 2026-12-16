#!/usr/bin/env python3

import os

os.environ["GSK_RENDERER"] = "cairo"
os.environ["GDK_DISABLE"] = "gl,vulkan"

from ctypes import CDLL
CDLL("libgtk4-layer-shell.so")

import gi
import json
import subprocess
import socket
import threading
import time

gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")

from gi.repository import Gtk, GLib, Gdk, Gio
from gi.repository import Gtk4LayerShell
from gi.repository import Pango
from datetime import datetime

NOTIFICATION_XML = """
<node>
    <interface name="org.freedesktop.Notifications">

        <method name="Notify">
            <arg name="app_name" type="s" direction="in"/>
            <arg name="replaces_id" type="u" direction="in"/>
            <arg name="app_icon" type="s" direction="in"/>
            <arg name="summary" type="s" direction="in"/>
            <arg name="body" type="s" direction="in"/>
            <arg name="actions" type="as" direction="in"/>
            <arg name="hints" type="a{sv}" direction="in"/>
            <arg name="expire_timeout" type="i" direction="in"/>

            <arg name="id" type="u" direction="out"/>
        </method>

        <method name="CloseNotification">
            <arg name="id" type="u" direction="in"/>
        </method>

        <method name="GetCapabilities">
            <arg name="capabilities" type="as" direction="out"/>
        </method>

        <method name="GetServerInformation">
            <arg name="name" type="s" direction="out"/>
            <arg name="vendor" type="s" direction="out"/>
            <arg name="version" type="s" direction="out"/>
            <arg name="spec_version" type="s" direction="out"/>
        </method>

        <signal name="NotificationClosed">
            <arg name="id" type="u"/>
            <arg name="reason" type="u"/>
        </signal>

        <signal name="ActionInvoked">
            <arg name="id" type="u"/>
            <arg name="action_key" type="s"/>
        </signal>

    </interface>
</node>
"""

notification_node = Gio.DBusNodeInfo.new_for_xml(
    NOTIFICATION_XML
    )

notification_interface = notification_node.interfaces[0]

notification_label = None
notification_window = None
notification_generation = 0
notification_connection = None
notification_picture = None
picture_box = None

next_notification_id = 1
active_notification_id = None
notification_records = {}

def close_notification(notification_id, reason):
    global active_notification_id

    notification_records.pop(notification_id, None)

    if notification_id == active_notification_id:
        notification_window.set_visible(False)
        active_notification_id = None

    notification_connection.emit_signal(
        None,
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
        "NotificationClosed",
        GLib.Variant("(uu)", (notification_id, reason))
        )

def hide_notification(notification_id, generation):

    if (
        notification_id == active_notification_id
        and generation == notification_generation
        ):
        close_notification(notification_id, 1)

    return GLib.SOURCE_REMOVE

def texture_from_image_data(image_data):

    width = image_data.get_child_value(0).get_int32()
    height = image_data.get_child_value(1).get_int32()
    rowstride = image_data.get_child_value(2).get_int32()
    has_alpha = image_data.get_child_value(3).get_boolean()
    bits_per_sample = image_data.get_child_value(4).get_int32()
    channels = image_data.get_child_value(5).get_int32()

    if bits_per_sample != 8:
        print(
            "unsupported bits per sample:",
            bits_per_sample
            )
        return None

    pixel_data = image_data.get_child_value(6)
    pixel_bytes = pixel_data.get_data_as_bytes()

    if channels == 4 and has_alpha:
        image_format = Gdk.MemoryFormat.R8G8B8A8

    elif channels == 3 and not has_alpha:
        image_format = Gdk.MemoryFormat.R8G8B8

    else:
        print(
            "unsupported image format:",
            channels,
            "channels, alpha:",
            has_alpha
        )

        return None

    texture = Gdk.MemoryTexture.new(
        width,
        height,
        image_format,
        pixel_bytes,
        rowstride
    )

    return texture

def texture_from_image_path(image_path):

    path = image_path

    if path.startswith("file://"):
        file = Gio.File.new_for_uri(path)
        path = file.get_path()

    try:
        return Gdk.Texture.new_from_filename(path)

    except GLib.Error as error:
        print("failed to load image path:", path)
        print(error)
        return None

def paintable_from_app_icon(app_icon):

    if app_icon.startswith("file://"):
        return texture_from_image_path(app_icon)

    if os.path.isabs(app_icon):
        return texture_from_image_path(app_icon)

    icon_theme = Gtk.IconTheme.get_for_display(
        Gdk.Display.get_default()
    )

    if not icon_theme.has_icon(app_icon):
        print("app icon not found:", app_icon)
        return None

    return icon_theme.lookup_icon(
        app_icon,
        None,
        120,
        1,
        Gtk.TextDirection.NONE,
        Gtk.IconLookupFlags.FORCE_REGULAR
    )


def resolve_notification_image(hints, app_icon):

    image_data = hints.lookup_value(
        "image-data",
        None
        )

    if image_data is None:
        image_data = hints.lookup_value(
            "image_data",
            None
        )

    if image_data is None:
        image_data = hints.lookup_value(
            "icon_data",
            None
        )

    if image_data is not None:
        print("image source: image-data")
        return texture_from_image_data(image_data)

    image_path = hints.lookup_value(
        "image-path",
        None
        )


    if image_path is None:
        image_path = hints.lookup_value(
            "image_path",
            None
        )

    if image_path is not None:

        image_path_string = image_path.get_string()

        print("image source: image-path")
        print("image_path:", image_path.get_string())
        return texture_from_image_path(
            image_path_string
            )

    if app_icon:
        print("image source: app_icon")
        print("app icon:", app_icon)

        return paintable_from_app_icon(
            app_icon
            )

    print("image source: none")
    return None

def on_notification_method_call(
    connection,
    sender,
    object_path,
    interface_name,
    method_name,
    parameters,
    invocation
    ):

    global next_notification_id, active_notification_id, notification_generation

    if method_name == "Notify":

        # unpack_start = time.perf_counter()

        app_name = parameters.get_child_value(0).get_string()
        replaces_id = parameters.get_child_value(1).get_uint32()
        summary = parameters.get_child_value(3).get_string()
        body = parameters.get_child_value(4).get_string()
        expire_timeout = parameters.get_child_value(7).get_int32()
        hints = parameters.get_child_value(6)
        app_icon = parameters.get_child_value(2).get_string()

        # art_start = time.perf_counter()

        paintable = resolve_notification_image(
            hints,
            app_icon
            )

        if paintable is not None:
            notification_picture.set_paintable(paintable)
            picture_box.set_visible(True)

        else:
            notification_picture.set_paintable(None)
            picture_box.set_visible(False)

        # art_lookup_duration = time.perf_counter() - art_start
        # print(f"art lookup took: {art_lookup_duration:.4f} seconds")
        # unpack_duration = time.perf_counter() - unpack_start
        # print(f"unpacking took: {unpack_duration:.4f} seconds")
        # print("Received at:", datetime.now().strftime("%H:%M:%S.%f"))
        # print("Application:", app_name)
        # print("Summary:", summary)
        # print("Body:", body)
        # print("Replaces ID:", replaces_id)
        # print("expire timeout:", expire_timeout)

        if replaces_id != 0 and replaces_id in notification_records:
            notification_id = replaces_id
        else:
            notification_id = next_notification_id
            next_notification_id += 1

        invocation.return_value(
            GLib.Variant("(u)", (notification_id,))
        )

        if (
            active_notification_id is not None
            and active_notification_id != notification_id
            ):

            close_notification(
                active_notification_id,
                4
                )


        notification_records[notification_id] = app_name

        active_notification_id = notification_id

        notification_generation +=1

        MAX_NOTIFICATION_CHARS = 25

        text_body = f"{body}"

        text_summary = f"{summary}"

        if len(text_body) > MAX_NOTIFICATION_CHARS:
            text_body = (
                text_body[:MAX_NOTIFICATION_CHARS]
                + "..."
            )
        if len(text_summary) > MAX_NOTIFICATION_CHARS:
            text_summary = (
                text_summary[:MAX_NOTIFICATION_CHARS]
                + "..."
            )

        display_text = f"{text_body}\n{text_summary}"

        # if len(display_text) > MAX_NOTIFICATION_CHARS:
        #     display_text = (
        #         display_text[:MAX_NOTIFICATION_CHARS]
        #         + "..."
        #     )

        notification_label.set_text(display_text)

        notification_window.set_visible(True)

        if expire_timeout > 0:

            GLib.timeout_add(
                expire_timeout,
                hide_notification,
                notification_id,
                notification_generation
            )

        elif expire_timeout == -1:

            GLib.timeout_add(
                5000,
                hide_notification,
                notification_id,
                notification_generation
            )

        elif expire_timeout == 0:
            pass

        print("Assigned notification ID:", notification_id)

    elif method_name == "GetCapabilities":

        invocation.return_value(
            GLib.Variant("(as)", ([],))
        )

    elif method_name == "GetServerInformation":

        invocation.return_value(
            GLib.Variant(
                "(ssss)",
                (
                    "Hyprbar Notifications",
                    "Hyprbar",
                    "0.1",
                    "1.2"
                )
            )
        )

    elif method_name == "CloseNotification":

        notification_id = parameters.unpack()[0]

        if notification_id in notification_records:
            print("Close requested for:", notification_id)
            close_notification(notification_id, 3)
            invocation.return_value(None)
        else:
            print("Invalid close requested for:", notification_id)
            invocation.return_dbus_error(
                "org.freedesktop.Notifications.InvalidNotification",
                "Notification ID does not exist"
            )

def on_bus_acquired(connection, name):

    global notification_connection

    notification_connection = connection

    registration_id = connection.register_object(
        "/org/freedesktop/Notifications",
        notification_interface,
        on_notification_method_call,
        None,
        None
    )

    print("Notification interface registered:", registration_id)

def on_name_acquired(connection, name):

    print("D-Bus name acquired:", name)

def on_name_lost(connection, name):

    print("failed to acquire or lost D-Bus name", name)

def dismiss_notification(gesture, n_press, x, y):

    print("NOTIFICATION CLICKED")

    if active_notification_id is not None:
        close_notification(active_notification_id, 2)

def on_activate(app):

    global notification_label
    global notification_window
    global notification_picture
    global picture_box

    app.hold()

    owner_id = Gio.bus_own_name(
         Gio.BusType.SESSION,
         "org.freedesktop.Notifications",
         Gio.BusNameOwnerFlags.DO_NOT_QUEUE,
         on_bus_acquired,
         on_name_acquired,
         on_name_lost
         )

    notification_window = Gtk.ApplicationWindow(application=app)

    notification_window.set_default_size(
    350,
    100
    )

    notification_window.set_resizable(False)

    Gtk4LayerShell.init_for_window(notification_window)

    Gtk4LayerShell.set_layer(
        notification_window,
        Gtk4LayerShell.Layer.TOP
        )

    Gtk4LayerShell.set_anchor(
        notification_window,
        Gtk4LayerShell.Edge.TOP,
        True
        )

    Gtk4LayerShell.set_anchor(
        notification_window,
        Gtk4LayerShell.Edge.RIGHT,
        True
        )

    Gtk4LayerShell.set_margin(
        notification_window,
        Gtk4LayerShell.Edge.TOP,
        20
        )

    Gtk4LayerShell.set_margin(
        notification_window,
        Gtk4LayerShell.Edge.RIGHT,
        20
        )

    notification_window.set_title("notifications")
 #   notification_window.set_default_size(200, 100)

    picture_box = Gtk.Box(
        orientation=Gtk.Orientation.HORIZONTAL,
        spacing=10)

    picture_box.add_css_class("picture-box")

    picture_box.set_overflow(
    Gtk.Overflow.HIDDEN
    )

    picture_box.set_visible(False)

    picture_box.set_valign(Gtk.Align.START)
    picture_box.set_halign(Gtk.Align.START)

    notification_picture = Gtk.Picture()
    notification_picture.set_size_request(80,80)
    notification_picture.add_css_class("notification-art")
    notification_picture.set_content_fit(Gtk.ContentFit.COVER)

    notification_box = Gtk.Box(
        orientation=Gtk.Orientation.HORIZONTAL,
        spacing=10,
    )

    notification_box.set_valign(Gtk.Align.START)
    notification_box.set_halign(Gtk.Align.START)


    notification_label = Gtk.Label(label="waiting for notification")

    notification_click = Gtk.GestureClick()
    notification_click.set_button(1)

    notification_label.set_xalign(0.0)
    notification_label.set_yalign(0.0)
#
#     notification_label.set_width_chars(20)
#
#     notification_label.set_max_width_chars(20)
#
#     notification_label.set_wrap(True)
#
#     notification_label.set_wrap_mode(
#         Pango.WrapMode.WORD_CHAR
#     )

    notification_click.connect(
        "pressed",
        dismiss_notification
        )

    notification_window.add_controller(notification_click)

    notification_box.append(picture_box)
    picture_box.append(notification_picture)
    notification_box.append(notification_label)
    notification_window.set_child(notification_box)

    css_provider = Gtk.CssProvider()

    css_provider.load_from_path(
        os.path.expanduser("~/.config/hyprbar-building/notif-style.css")
    )

    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(),
        css_provider,
        Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

app = Gtk.Application(
    application_id="notifications.desktop"
)

app.connect(
    "activate",
    on_activate
)

app.run()

