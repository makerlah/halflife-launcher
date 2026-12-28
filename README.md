# Half-Life Launcher

A small native Linux launcher for the Half-Life games: one button per game.

- Half-Life, Opposing Force and Blue Shift
- Black Mesa
- Half-Life 2, Episode One and Episode Two
- Half-Life: Alyx
- Half-Life 3

The launcher does not include any games.

![Main launcher screen](Main-Launcher-Screen.png)

![Settings screen](Settings-Screen.png)

## Download
Get `halflife-launcher-x86_64.AppImage` from the
[latest release](https://github.com/makerlah/halflife-launcher/releases/latest),
then:

    chmod +x halflife-launcher-x86_64.AppImage
    ./halflife-launcher-x86_64.AppImage

Built on Debian 13 (build from source if it does not start on older distros).
The AppImage bundles `umu-run` for Windows games (requires `python3`); if
`umu-run` is already installed via your distro, the system copy is used first.
The first Windows game launch downloads Proton, which requires internet and
takes a moment.

## Set up & usage
Click the gear icon (bottom right), pick a game, choose Windows or Linux, select
its program and click **Save**. Unconfigured games show `"Not set up: click the gear"`.

- **Bundled installs:** tick the HL1 (`Half-Life` + `Opposing Force` + `Blue Shift`)
  or HL2 (`Half-Life 2` + Episodes) bundled boxes to hide add-on buttons when
  they share one install.
- **Optional games:** tick **"I have Black Mesa installed"** or
  **"Half-Life 3 has been released"** to show them in the menu. Checkboxes can
  be saved before setting paths.
- **Windows games:** supports `.exe`, `.bat`, and `.cmd` files. Leave Wine
  prefix blank to use the shared default prefix.
- **Stopping games:** click the stop button (`■`) next to any running game to
  kill it individually, or the stop button next to the gear icon to kill all
  running games.

## Updates
The launcher checks GitHub Releases automatically on start. In the bottom left
of Settings:

- **AppImage:** click **Update** to replace the AppImage in place, then
  **Restart**.
- **Source build:** click **Get** to open the latest release page.

Your `config.json` and custom `banner.png` are preserved across updates.

## Where files are kept

| | AppImage | Built from source |
|---|---|---|
| `config.json`, custom `banner.png` | `~/.config/halflife-launcher/` | next to the program |
| Default Wine prefix | `~/.local/share/halflife-launcher/prefix/` | `prefix/` next to the program |
| Bundled `umu-run` cache | `~/.local/share/halflife-launcher/umu-run` | uses system `umu-run` |
| Logs | `~/.cache/halflife-launcher/` | `~/.cache/halflife-launcher/` |

To use a custom banner, place a `banner.png` (about 2280x318) in the config
folder above. On first run, the AppImage imports any `config.json` or
`banner.png` placed next to it without overwriting existing files.

## Building from source
Written in Rust with `eframe`/`egui` and `rfd` (no WebView). Needs Rust/Cargo,
gcc, and OpenGL/X11/GTK3 development headers:

    # Debian / Ubuntu / Mint
    sudo apt install gcc pkg-config libgl1-mesa-dev libx11-dev libxkbcommon-dev libgtk-3-dev
    # Fedora
    sudo dnf install gcc pkgconf-pkg-config mesa-libGL-devel libX11-devel libxkbcommon-devel gtk3-devel
    # Arch
    sudo pacman -S gcc pkgconf libgl libx11 libxkbcommon gtk3

    cargo run --release

For Windows games when running from source, install
[umu-launcher](https://github.com/Open-Wine-Components/umu-launcher/releases).

To build an AppImage (needs `wget` and `tar`; downloads `appimagetool` and the
`umu-launcher` zipapp automatically):

    ./build-appimage.sh v2.0.0

The legacy Go version is preserved on the
[`Legacy-Go`](https://github.com/makerlah/halflife-launcher/tree/Legacy-Go)
branch and shares the same `config.json` format.

## Notes
- Half-Life: Alyx requires a VR headset (or the no-VR mod).
- Default launch options assume the standard game folder layout.
- `wmctrl` (optional) is used on X11/XWayland to clear `"Launching ..."` as
  soon as a game window opens.

## License
Copyright (C) 2026 makerlah

Licensed under the GNU Affero General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
The license covers the launcher code. Half-Life names, logos and artwork belong to Valve.
