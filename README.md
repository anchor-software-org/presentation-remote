# Presentation Remote

An [Anchor](https://github.com/anchor-software-org/anchor) extension that turns your phone into a
slide clicker, with a talk timer.

- **Next** and **Previous** change the slide.
- **Start** begins the slideshow and the timer. **End** stops both.
- **Black** blanks the screen, and brings the slide back when you press it again.
- **Talk length** shows how much time is left, and changes color when you're running out.
- **Vibration** lets you use it without looking: one click for Next, two for Previous, and a buzz when
  time is running low and when it's up.

Click your slides on the PC first: the buttons press keys in whichever window is in use there.

## Works with

LibreOffice Impress, and other programs that use the usual keys: F5, Page Up, Page Down, B and
Escape. Choose **Google Slides** under **Slides are in** if you present from a browser.

- **Sway, Hyprland** and other desktops with a virtual keyboard: nothing to set up.
- **GNOME and KDE on Wayland:** your PC asks once to allow remote control. The answer is remembered
  in `~/.local/state/anchor-presentation-remote`.
- **X11:** nothing to set up.

It doesn't use the network.

## Install

In Anchor Desktop, open **Extensions**, then **Browse**. Turn on community extensions, then click
**Install** and **Enable** next to Presentation Remote.

To run it from source, clone this repository and
[anchor-software-org/extensions](https://github.com/anchor-software-org/extensions) side by side,
then run this in `extensions`:

```sh
cargo ext link ../presentation-remote
```
