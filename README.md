# Half-Life Launcher

A small launcher for the Half-Life games on Linux: one button per game.

- Half-Life, Opposing Force and Blue Shift
- Black Mesa (tick "I have Black Mesa installed" in settings to add it to the menu)
- Half-Life 2, Episode One and Episode Two
- Half-Life: Alyx
- Half-Life 3 (tick once it has been released to add it to the menu)

The launcher does not include any games.

![Main launcher screen](Main%20Launcher%20Screen.png)

![Settings screen](Settings%20Screen.png)

## Download
Get `halflife-launcher-x86_64.AppImage` from the
[latest release](https://github.com/makerlah/halflife-launcher/releases/latest),
then:

    chmod +x halflife-launcher-x86_64.AppImage
    ./halflife-launcher-x86_64.AppImage

It is built on Debian 13, so it may not run on older distros. Build from source
if it does not start. Windows games also need
[umu-launcher](#installing-umu-launcher).

## Updates
The Rust launcher checks GitHub Releases automatically on start and shows a
**Check for updates** control next to the version number in the bottom left of
the settings window:

- **AppImage builds:** click **Update** to download the latest AppImage in place,
  then click **Restart**. Your settings are kept.
- **Source builds:** click **Get** to open the latest release page in your
  browser, or pull and rebuild from source.

You can also replace the AppImage manually at any time; your settings are kept.

To publish a release, build it with its tag so it shows the right version:

    cd rust
    ./build-appimage.sh v1.2.0
    gh release create v1.2.0 halflife-launcher-x86_64.AppImage --target main --title v1.2.0 --generate-notes

## Installing umu-launcher
Only needed for Windows versions of the games. It is not included in the
launcher. Check whether you already have it with `umu-run --help`.

**Arch Linux** (enable the `multilib` repository first):

    sudo pacman -S umu-launcher

**Nobara:**

    sudo dnf install umu-launcher

**NixOS:** add `pkgs.umu-launcher` to your configuration.

**Debian, Ubuntu, Mint, Fedora, openSUSE and others:** install the official
single-file version. It needs `python3`.

    wget https://github.com/Open-Wine-Components/umu-launcher/releases/download/1.4.4/umu-launcher-1.4.4-zipapp.tar
    tar -xf umu-launcher-1.4.4-zipapp.tar
    sudo install -Dm755 umu/umu-run /usr/local/bin/umu-run

This version does not update itself. Check the
[umu-launcher releases](https://github.com/Open-Wine-Components/umu-launcher/releases)
for newer ones. The first game start downloads Proton, so it needs internet and
takes a while.

## Set up the games
Open the gear button (bottom right), pick a game, choose Windows or Linux, select
the program and press Save. No scripts are needed or written. A game that has no
settings yet shows "Not set up: click the gear" when clicked.

- If Half-Life, Opposing Force and Blue Shift are one install, tick their
  bundled box. Their buttons are then hidden. Start them from Half-Life.
- Tick the bundled box if Half-Life 2 and both episodes are one install. The
  episode buttons are then hidden. Start them from Half-Life 2's menu.
- Tick "I have Black Mesa installed" and save to add Black Mesa to the menu.
- Tick "Half-Life 3 has been released" and save to add it to the menu.
- Checkboxes can be toggled and saved even before picking executable paths.
- Windows games can be an `.exe` or a `.bat`/`.cmd` file and need
  `umu-launcher`. With a batch file, check that the launch options field holds
  only what the batch file expects.
- A blank Wine prefix means one shared default prefix (see below).

### Running & stopping games
- While a game is starting, `"Launching <game>..."` is shown and clears once the
  game window opens.
- Each running game shows a small stop button (`■`) next to its entry so you can
  kill that game individually.
- The stop button (`■`) next to the settings gear kills all running games at
  once.

## Where files are kept

| | AppImage | Built from source |
|---|---|---|
| `config.json`, your `banner.png` | `~/.config/halflife-launcher/` | next to the program |
| Default Wine prefix | `~/.local/share/halflife-launcher/prefix/` | `prefix/` next to the program |
| Logs | `~/.cache/halflife-launcher/` | `~/.cache/halflife-launcher/` |

On start, the AppImage copies a `config.json` or `banner.png` found next to it
into its config folder, unless one is already there. The Rust and Go versions
share the same `config.json` format.

## Banner
The banner is built into the program. To use your own, add a `banner.png`
(about 2280x318) in the folder shown above.

## Building from source

### Rust version (`rust/`, recommended)
Built natively with `eframe`/`egui` and `rfd` (no WebView). Needs Rust/Cargo,
gcc, and the OpenGL/X11/GTK3 development headers:

    # Debian / Ubuntu / Mint
    sudo apt install gcc pkg-config libgl1-mesa-dev libx11-dev libxkbcommon-dev libgtk-3-dev
    # Fedora
    sudo dnf install gcc pkgconf-pkg-config mesa-libGL-devel libX11-devel libxkbcommon-devel gtk3-devel
    # Arch
    sudo pacman -S gcc pkgconf libgl libx11 libxkbcommon gtk3

    cd rust
    cargo run --release

To make the AppImage, run `cd rust && ./build-appimage.sh`. It also needs
`wget`, and downloads `appimagetool` the first time.

### Legacy Go version (`GO Version/`)
Needs Go (the version in `GO Version/go.mod` or newer), gcc, and the OpenGL/X11
headers:

    # Debian / Ubuntu / Mint
    sudo apt install golang gcc libgl1-mesa-dev xorg-dev libxkbcommon-dev libwayland-dev wayland-protocols
    # Fedora
    sudo dnf install golang gcc libX11-devel libXcursor-devel libXrandr-devel libXinerama-devel libXi-devel mesa-libGL-devel libXxf86vm-devel libxkbcommon-devel wayland-devel wayland-protocols-devel
    # Arch
    sudo pacman -S go gcc libgl libx11 libxcursor libxrandr libxinerama libxi libxxf86vm libxkbcommon wayland wayland-protocols

    cd "GO Version"
    go build -tags x11
    ./halflife-launcher

## Notes
- Alyx needs a VR headset. VR through umu outside Steam can be fiddly; you can
  use the no-VR mod instead.
- The default launch options assume the usual game folder layout.
- `wmctrl` (optional) is used on X11/XWayland to clear the `"Launching ..."`
  status as soon as a game's window appears.

## License
Copyright (C) 2026 makerlah

Licensed under the GNU Affero General Public License, version 3 or (at your option) any later version. See [LICENSE](GO%20Version/LICENSE).
The license covers the launcher code. Half-Life names, logos and artwork belong to Valve.
