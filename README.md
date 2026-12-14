# Half-Life Launcher

A small launcher for the Half-Life games on Linux: one button per game.

- Half-Life, Opposing Force and Blue Shift
- Half-Life 2, Episode One and Episode Two
- Half-Life: Alyx
- Half-Life 3, tick that once it has been released, and it will be added to the menu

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
To update, download the newest AppImage from the
[latest release](https://github.com/makerlah/halflife-launcher/releases/latest)
and replace the old one. Your settings are kept. The version is shown in the
bottom left of the settings window.

To publish a release, build it with its tag so it shows the right version:

    ./build-appimage.sh v1.1.0
    gh release create v1.1.0 halflife-launcher-x86_64.AppImage --target main --title v1.1.0 --generate-notes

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
settings yet shows "Not set up" when clicked.

- If Half-Life, Opposing Force and Blue Shift are one install, tick their
  bundled box. Their buttons are then hidden. Start them from Half-Life.
- Tick the bundled box if Half-Life 2 and both episodes are one install. The
  episode buttons are then hidden. Start them from Half-Life 2's menu.
- Windows games can be an `.exe` or a `.bat`/`.cmd` file and need
  `umu-launcher`. With a batch file, check that the launch options field holds
  only what the batch file expects.
- A blank Wine prefix means one shared default prefix (see below).
- Tick "Half-Life 3 has been released" and save to add it to the menu.

## Where files are kept

| | AppImage | Built from source |
|---|---|---|
| `config.json`, your `banner.png` | `~/.config/halflife-launcher/` | next to the program |
| Default Wine prefix | `~/.local/share/halflife-launcher/prefix/` | `prefix/` next to the program |
| Logs | `~/.cache/halflife-launcher/` | `~/.cache/halflife-launcher/` |

On start, the AppImage copies a `config.json` or `banner.png` found next to it
into its config folder, unless one is already there.

## Banner
The banner is built into the program. To use your own, add a `banner.png`
(about 2280x318) in the folder shown above.

## Building from source
Needs Go (the version in `go.mod` or newer), gcc, and the OpenGL/X11 headers.

    # Debian / Ubuntu / Mint
    sudo apt install golang gcc libgl1-mesa-dev xorg-dev libxkbcommon-dev libwayland-dev wayland-protocols
    # Fedora
    sudo dnf install golang gcc libX11-devel libXcursor-devel libXrandr-devel libXinerama-devel libXi-devel mesa-libGL-devel libXxf86vm-devel libxkbcommon-devel wayland-devel wayland-protocols-devel
    # Arch
    sudo pacman -S go gcc libgl libx11 libxcursor libxrandr libxinerama libxi libxxf86vm libxkbcommon wayland wayland-protocols

    go build -tags x11
    ./halflife-launcher

The first build takes a few minutes. Drop `-tags x11` for a native Wayland build.

To make the AppImage, run `./build-appimage.sh`. It also needs `wget`, and
downloads `appimagetool` the first time.

## Notes
- Alyx needs a VR headset. VR through umu outside Steam can be fiddly; you can
  use the no-VR mod instead.
- The default launch options assume the usual game folder layout.

## License
Copyright (C) 2026 makerlah

Licensed under the GNU Affero General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
The license covers the launcher code. Half-Life names, logos and artwork belong to Valve.
