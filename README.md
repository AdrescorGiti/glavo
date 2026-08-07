# Glavo

**Glavo** is a minimalist and stylish Linux terminal featuring a Liquid Glass effect, built in Rust using the GTK4 graphical framework and the VTE4 engine.

### Key Features:

* **Liquid Glass Interface:** A fully transparent matte window with a neutral dark background (or a customizable color), supporting system-level blur from window managers like KWin.
* **Smart T9 Input Bar:** Commands are typed not inside the terminal itself, but in a dedicated input line at the bottom. The built-in intelligent auto-completion engine offers up to three command suggestions that can be cycled with arrow keys, clicked with the mouse, or confirmed with the Tab key.
* **Dynamic T9 Learning:** The system automatically parses `--help` documentation of entered utilities on the fly to expand its command dictionary.
* **Extensive Preset Database:** A massive built-in database of utilities and package managers with support for various distributions (including Arch/CachyOS, Debian, and Bedrock Linux).
* **Smooth Scaling:** Real-time zooming of the terminal font size using `Ctrl` and the mouse scroll wheel, while the bottom input panel retains a stable, readable size.
* **Deep Customization (`glavo` Commands):** Direct control over background color (`glavo bg`), transparency (`glavo opacity` / `glavo transpety`), text color (`glavo textcolor`), font size (`glavo font`), or resetting to default settings (`glavo reset`) straight from the input line.
* **System Integration:** Instant launch of `fastfetch` at startup, quick web searches (`glavo search`), opening websites (`glavo web`), and checking the weather (`glavo weather`).
