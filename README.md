# RustMacro

A small keyboard and mouse macro runner for Linux, written in Rust. It listens for trigger keys on input devices you
choose and replays scripted key presses, clicks and mouse movements through virtual devices.

> **Note:** this is a personal project for learning Rust. It has only been tested on my machine. It reads raw input
> devices and generates real input, so run it at your own risk.

## Why I built it

I wanted something like [AutoHotkey](https://www.autohotkey.com/) for Linux, and I could not find an equivalent that
worked on Wayland, so I wrote one.

The included macros were written for Stardew Valley (mainly animation cancelling) and grew over time.

## How it works

Wayland does not give an ordinary application a general way to watch global input or send input to other windows.
RustMacro works below the compositor instead, using two Linux kernel interfaces:

- **evdev** (`/dev/input/event*`) to read key presses from your physical devices.
- **uinput** (`/dev/uinput`) to create a virtual keyboard (`virtual-macro-keyboard`) and a virtual mouse
  (`virtual-macro-mouse`). The system treats their events like input from real hardware.

```
physical devices --evdev--> listener threads --channel--> main thread (trigger key -> macro)
                                                              |
                                                              v
focused window <-- compositor <-- uinput virtual devices <-- macro threads
```

There is one listener thread per selected device and two macro threads: one for one-shot macros and one for repeating
macros. Triggering a repeating macro starts it, triggering it again stops it, and triggering a different repeating
macro switches to that one.

## Setup

### Requirements

- Linux with the `uinput` kernel module.
- A Rust toolchain, version 1.91.1 or newer, and `make`.
- A keyboard or mouse that can send the F13 to F24 keys, for example through its remapping software. Otherwise, change
  the trigger keys in the source.

I use it on Arch Linux with KDE Plasma. Other distributions and desktops are untested.

### Device permissions

Your user needs to read `/dev/input/event*` and write to `/dev/uinput`. One way to grant this:

```sh
sudo modprobe uinput
echo 'KERNEL=="uinput", GROUP="input", MODE="0660", OPTIONS+="static_node=uinput"' |
    sudo tee /etc/udev/rules.d/99-uinput.rules
sudo udevadm control --reload-rules
sudo udevadm trigger
sudo usermod -aG input "$USER"
```

Log out and back in afterwards.

**Security:** members of the `input` group can read every keystroke on the system, so any program running as your user
could too. Only do this if you accept that.

### Choose input devices

RustMacro asks for two event devices:

```sh
make list_keyboard   # devices ending in event-kbd
make list_mouse      # devices ending in event-mouse
```

Each line ends with the event name that the device currently has, for example:

```
usb-Example_Keyboard-event-kbd -> ../event2
usb-Example_Mouse-event-mouse -> ../event9
usb-Example_Mouse-if01-event-kbd -> ../event10
```

Both inputs are treated the same way: any key press from either device can trigger a macro. Pick the devices that send
your trigger keys. A mouse with programmable buttons often sends key presses through a separate `event-kbd` entry, and
in that case you should enter that one as the mouse input (`event10` above). Do not enter the same device twice, or each
press is handled twice.

The answers are saved to `config.toml` in the directory you run the program from.

Event numbers can change after a reboot or after replugging a device. If triggers stop working, delete `config.toml`
and choose again.

## Usage

```sh
make run      # build in release mode and run
make build    # build only; the binary is target/release/RustMacro
make clean    # remove build output
```

| Key | Macro           | Type     | What it does                                                             |
|-----|-----------------|----------|--------------------------------------------------------------------------|
| F13 | AnimationCancel | one-shot | Left click, then Delete + Right Shift + R to cancel the animation         |
| F14 | BreakTree       | one-shot | The same sequence three times                                             |
| F15 | GambleCoins     | repeats  | Left click about three times a second                                     |
| F16 | UpgradeDrawer   | one-shot | Press 5, wait, then left click                                            |
| F23 | SkullCaverns    | repeats  | Scripted route that loots two mine chests and reloads the level           |
| F24 | Quit            |          | Exits the program                                                         |

To stop everything, press **F24** on one of the selected devices, or press **Ctrl+C** in the terminal.

### Writing a macro

1. Add a file in `src/macro/scripts/` with a type that implements the `GenericMacro` trait
   ([`src/macro/traits.rs`](src/macro/traits.rs)): a name, a trigger key, a type (`ONCE` or `INFINITE`) and an
   `execute` method. An optional `setup` method runs before every execution.
2. Declare the module in `src/macro/scripts/mod.rs`.
3. Register it in `create_and_load_macro_registry` in `src/main.rs`.
4. If it presses a key or button that is not enabled yet, enable it in `src/virtual/keyboard.rs` or
   `src/virtual/mouse.rs`. Otherwise the event is dropped with a warning.

[`animation_cancel.rs`](src/macro/scripts/animation_cancel.rs) is a short example.

## Limitations

- Macros and key bindings are compiled in. Changing them means editing the source and rebuilding.
- Trigger keys are not intercepted, so the focused application receives them too.
- Macros send input to whatever window has focus. They do not check that the game is running.
- Mouse movement is relative. The distance on screen depends on pointer acceleration, and the SkullCaverns route also
  depends on screen layout, resolution and in-game position.
- A repeating macro stops only after its current iteration finishes, which takes several seconds for SkullCaverns.
  Quitting the program ends it immediately.
- Only key and button presses can trigger macros, not releases, mouse movement or key combinations.
- Devices are selected by `eventN` name and are not reconnected if unplugged.
- There are no automated tests.
