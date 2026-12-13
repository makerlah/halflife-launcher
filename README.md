# Half-Life Launcher

## Building from source
Needs Go 1.22 or newer, gcc, and the OpenGL/X11 headers.
To skip the Wayland headers, build with `go build -tags x11`.

    # Debian / Ubuntu / Mint
    sudo apt install golang gcc libgl1-mesa-dev xorg-dev libxkbcommon-dev libwayland-dev wayland-protocols
    # Fedora
    sudo dnf install golang gcc libX11-devel libXcursor-devel libXrandr-devel libXinerama-devel libXi-devel mesa-libGL-devel libXxf86vm-devel libxkbcommon-devel wayland-devel wayland-protocols-devel
    # Arch
    sudo pacman -S go gcc libgl libx11 libxcursor libxrandr libxinerama libxi libxxf86vm libxkbcommon wayland wayland-protocols

    go mod tidy      # downloads the Fyne GUI library
    go build
    ./halflife-launcher

The first build takes a few minutes.

## Windows
The launcher also runs natively on Windows. Games start directly, so
`umu-launcher` and Wine prefixes are not needed.

To build the `.exe` from Linux (Debian, Ubuntu or Mint):

    sudo apt install gcc-mingw-w64-x86-64
    CGO_ENABLED=1 GOOS=windows GOARCH=amd64 CC=x86_64-w64-mingw32-gcc go build -ldflags -H=windowsgui -o halflife-launcher.exe

On Windows itself, install Go and a MinGW-w64 gcc (for example through MSYS2),
then run `go build -ldflags -H=windowsgui`.

## Set up the games
Open the gear button (bottom right), pick a game, choose Windows or Linux, select
the program and press Save. Settings are kept in `config.json` next to the
launcher. No scripts are needed or written.

- Tick the bundled box if Half-Life 2 and both episodes are one install. The
  episodes are grayed out in Configure and hidden on the main screen. Start
  them from Half-Life 2's menu.
- Windows games can be an `.exe` or a `.bat`/`.cmd` file. With a batch file,
  check that the launch options field holds only what the batch file expects.
- On Linux, Windows games need `umu-launcher` installed.
- A blank Wine prefix means a `prefix` folder next to the launcher, shared by
  all games that leave it blank.
- Logs are in `~/.cache/halflife-launcher/` (on Windows,
  `%LocalAppData%\halflife-launcher\`).
- Tick "Half-Life 3 has been released" to add it to the menu.

## Banner
The banner is built into the program. To use your own, put a `banner.png`
(about 2280x314) next to it.

## Notes
- Alyx needs a VR headset, and VR through umu outside Steam can be fiddly, you can use the no vr mod optionally
- The default launch options assume the usual game folder layout.

## License
Copyright (C) 2026 makerlah

Licensed under the GNU Affero General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
The license covers the launcher code. Half-Life names, logos and artwork belong to Valve.
