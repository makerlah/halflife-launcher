#!/bin/sh
# Builds halflife-launcher-x86_64.AppImage in this folder (with umu-run bundled).
# For a release, give its tag: ./build-appimage.sh v2.0.0
# Needs Rust (cargo), gcc, the X11/OpenGL/GTK3 headers, wget, tar and an internet connection.
set -e
cd "$(dirname "$0")"
version=${1:-dev}
umu_version=${UMU_VERSION:-1.4.4}

tool=build/appimagetool
umu_bin=build/umu-run
appdir=build/AppDir
mkdir -p build
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin"

echo "Compiling..."
LAUNCHER_VERSION="$version" cargo build --release
cp target/release/halflife-launcher "$appdir/usr/bin/halflife-launcher"

if [ ! -x "$umu_bin" ]; then
    echo "Downloading umu-launcher ${umu_version} zipapp..."
    umu_tar="build/umu-launcher-${umu_version}-zipapp.tar"
    wget -O "$umu_tar.part" "https://github.com/Open-Wine-Components/umu-launcher/releases/download/${umu_version}/umu-launcher-${umu_version}-zipapp.tar"
    mv "$umu_tar.part" "$umu_tar"
    tar -xf "$umu_tar" -C build umu/umu-run
    chmod +x build/umu/umu-run
    mv build/umu/umu-run "$umu_bin"
    rmdir build/umu 2>/dev/null || true
    rm -f "$umu_tar"
fi
cp "$umu_bin" "$appdir/usr/bin/umu-run"
chmod +x "$appdir/usr/bin/umu-run"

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
