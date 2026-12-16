import gi

gi.require_version("Gtk", "4.0")

from gi.repository import Gtk, Gio, GLib

mpris_labels = []

selected_player = None

animation_title = ""
animation_character_count = 0
animation_timer_id = None
animation_old_title = ""

connection = Gio.bus_get_sync(
    Gio.BusType.SESSION,
    None
    )

def add_player(name):
    players[name] = Gio.DBusProxy.new_sync(
        connection,
        Gio.DBusProxyFlags.NONE,
        None,
        name,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
        None
        )
    players[name].connect("g-properties-changed", on_player_changed)

def on_name_owner_changed(
    connection,
    sender_name,
    object_path,
    interface_name,
    signal_name,
    parameters,
    user_data
    ):
    name, old_owner, new_owner = parameters.unpack()

    global selected_player

    if name.startswith("org.mpris.MediaPlayer2.") and "firefox" not in name.lower():
        if new_owner:
            add_player(name)
            select_player()
            update_mpris_labels()
        else:
            closed_player = players.pop(name, None)

            if closed_player is selected_player:
                selected_player = None
                select_player()
                update_mpris_labels()



        print("player:", name)
        print("old owner:", old_owner)
        print("new owner:", new_owner)

connection.signal_subscribe(
    "org.freedesktop.DBus",
    "org.freedesktop.DBus",
    "NameOwnerChanged",
    "/org/freedesktop/DBus",
    None,
    Gio.DBusSignalFlags.NONE,
    on_name_owner_changed,
    None
    )

# def animation_step():
#     global animation_character_count, animation_timer_id
#
#     animation_character_count += 1
#
#     if animation_character_count <= len(animation_old_title):
#         erased_text = (
#             " " * animation_character_count
#             + animation_old_title[animation_character_count:]
#             )
#
#         for label in mpris_labels:
#             label.set_text(erased_text)
#
#         return True
#
#     typing_character_count = animation_character_count - len(animation_old_title)
#
#     for label in mpris_labels:
#         label.set_text(animation_title[:typing_character_count])
#
#     if typing_character_count >= len(animation_title):
#         animation_timer_id = None
#         return False
#
#     return True

def animation_step():
    global animation_character_count, animation_timer_id

    animation_character_count += 1

    animated_text = (
        animation_title[:animation_character_count]
        + animation_old_title[animation_character_count:]
    )

    for label in mpris_labels:
        label.set_text(animated_text)

    if animation_character_count >= max(
        len(animation_title),
        len(animation_old_title)
    ):
        animation_timer_id = None
        return False

    return True





def get_playback_status(proxy):
    playback_status = proxy.get_cached_property("PlaybackStatus")

    if playback_status is None:
        return None

    return playback_status.unpack()

def now_playing():

    if selected_player is None:
        return ""


    metadata = selected_player.get_cached_property("Metadata")

    if metadata is None:
        return ""


    metadata = metadata.unpack()
    song_title = metadata.get("xesam:title", "")
    artists = metadata.get("xesam:artist", [])
    if not song_title:
        return ""
    current_track = f'{",".join(artists)} - {song_title}' #f'' - fstring - joins strings together
    return current_track

def toggle_playback():
    if selected_player is None:
        return

    selected_player.call_sync(
    "PlayPause", # -method, tells tauon what to do
    None, # paramter for arguments - playpause requires no arguments
    Gio.DBusCallFlags.NONE, # flag- options controlling the dbus call
    -1, #timeout ms - how long to wait for a repsponse
    None #cancellable - allows the operation to be cancelled
    )

def next_track():
    if selected_player is None:
        return

    selected_player.call_sync(
    "Next", # -method, tells tauon what to do
    None, # paramter for arguments - playpause requires no arguments
    Gio.DBusCallFlags.NONE, # flag- options controlling the dbus call
    -1, #timeout ms - how long to wait for a repsponse
    None #cancellable - allows the operation to be cancelled
    )

def previous_track():
    if selected_player is None:
        return

    selected_player.call_sync(
    "Previous", # -method, tells tauon what to do
    None, # paramter for arguments - playpause requires no arguments
    Gio.DBusCallFlags.NONE, # flag- options controlling the dbus call
    -1, #timeout ms - how long to wait for a repsponse
    None #cancellable - allows the operation to be cancelled
    )

def update_mpris_labels():
    global animation_title
    global animation_character_count
    global animation_timer_id
    global animation_old_title

    title = now_playing()

    if animation_timer_id is not None:
        GLib.source_remove(animation_timer_id)
        animation_timer_id = None

    if mpris_labels:
        animation_old_title = mpris_labels[0].get_text()

    animation_title = title
    animation_character_count = 0

    if not animation_title:
        for label in mpris_labels:
            label.set_text("")
        return

    animation_timer_id = GLib.timeout_add(10, animation_step)



def mpris_playing():
    Currenty_playing = Gtk.Label(label = now_playing())
    mouse_gesture = Gtk.GestureClick()
    mouse_gesture.set_button(0)
    Currenty_playing.add_controller(mouse_gesture)
    mpris_labels.append(Currenty_playing)
    #print("MPRIS labels created:", len(mpris_labels))
    mouse_gesture.connect("pressed", on_mouse_pressed)
    return Currenty_playing

def on_mouse_pressed(gesture, n_press, x, y):
    mouse_button = gesture.get_current_button()
    if mouse_button == 3:
        next_track()
    elif mouse_button == 1:
        toggle_playback()
    elif mouse_button == 2:
        previous_track()

def remove_mpris_label(label):
    if label in mpris_labels:
        mpris_labels.remove(label)

result = connection.call_sync(
    "org.freedesktop.DBus",
    "/org/freedesktop/DBus",
    "org.freedesktop.DBus",
    "ListNames",
    None,
    GLib.VariantType.new("(as)"),
    Gio.DBusCallFlags.NONE,
    -1,
    None
    )

players = {}

names = result.unpack()[0]





# for name, proxy in players.items():
    # print(name, get_playback_status(proxy))


def get_active_player():
    for name, proxy in players.items():
        if get_playback_status(proxy) == "Playing":
            return proxy

    return None



def select_player():
    global selected_player

    active_player = get_active_player()

    if active_player is not None:
        selected_player = active_player
    elif selected_player is None and players:
        selected_player = next(iter(players.values()))






def on_player_changed(proxy, changed_properties, invalidated_properties):
    global selected_player

    changed_data = changed_properties.unpack()

    if "Metadata" in changed_data and proxy is selected_player:
        update_mpris_labels()

    if "PlaybackStatus" in changed_data:
        if get_playback_status(proxy)  == "Playing":
            selected_player = proxy
            update_mpris_labels()

        if selected_player is not None:
           #print("selected player:", active_player.get_name())
            # print("selected player:", selected_player.get_name())
            print("Event from:", proxy.get_name())
            print("Status:", get_playback_status(proxy))
            print("Selected:", selected_player.get_name())

    # update_mpris_labels()

for name in names:
    #print(name)
    if name.startswith("org.mpris.MediaPlayer2") and "firefox" not in name.lower():
        add_player(name)

select_player()

if selected_player is not None:
    print("Initial player:", selected_player.get_name())
else:
    print("No player currently playing")












