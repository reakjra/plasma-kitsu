# plasma-kitsu

my kde utility widgets and stuff

basically just an overlay like gamebar, a glyphs picker and an ocr translator

| Overlay                                          | Glyphs picker                                               |
|:---|:---|
| <img src="assets/overlay.jpeg"/>   | <img src="assets/glyphs.jpeg"/>               |


## Install

Plasma 6 wayland, rust 1.88, bla bla. The script tells you if something else is missing anyway

```sh
./install.sh
```

itt builds Kitsu, installs it in `~/.local` and asks which keybinds you want

These are optional:

\- `tesseract` with the data for your languages and `translate-shell`: the screen translator uses them by default. it can use Google Vision and DeepL with your own API keys. Also heartfully fuck you google

\- `cava`: the audio visualizer in the media widget

\- `mangohud`: uhh its used for the fps limiter, since it writes in the MangoHud.conf file

To update pull and run `./install.sh` again. To remove it:

```sh
./install.sh --uninstall
```

Written stuff like notes wont be removed though

## Use (default stuff)

| Shortcut | Command | |
| --- | --- | --- |
| Meta+Alt+. | `plasma-kitsu glyphs` | Glyphs picker |
| Meta+Alt+T | `plasma-kitsu translate` | screencopies the whole screen and translates it with the OCR |
| Meta+Alt+C | `plasma-kitsu color` | Color picker |
| Meta+Alt+G | `plasma-kitsu overlay` | Toggle the overlay |
| | `plasma-kitsu settings` | Settings app |

## License

GPL-3.0-or-later
