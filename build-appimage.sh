#!/bin/sh
# Builds halflife-launcher-x86_64.AppImage in this folder.
# For a release, give its tag: ./build-appimage.sh v1.1.0
# Needs Rust (cargo), gcc, the X11/Wayland/OpenGL headers, wget and an internet connection.
set -e
cd "$(dirname "$0")"
version=${1:-dev}

tool=build/appimagetool
appdir=build/AppDir
mkdir -p build
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin"

echo "Compiling..."
LAUNCHER_VERSION="$version" cargo build --release
cp target/release/halflife-launcher "$appdir/usr/bin/halflife-launcher"

cp packaging/halflife-launcher.desktop packaging/halflife-launcher.png "$appdir/"
ln -s usr/bin/halflife-launcher "$appdir/AppRun"

if [ ! -x "$tool" ]; then
    echo "Downloading appimagetool..."
    wget -O "$tool.part" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
    chmod +x "$tool.part"
    mv "$tool.part" "$tool"
fi

echo "Packaging..."
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "$appdir" halflife-launcher-x86_64.AppImage
echo "Done: $(pwd)/halflife-launcher-x86_64.AppImage"
