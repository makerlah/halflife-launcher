// Where the launcher keeps its files.
package main

import (
	"os"
	"path/filepath"
	"strings"
)

// appImage is the path of the .AppImage file being run, or "" otherwise.
// APPDIR is checked too, in case APPIMAGE was inherited from another app.
func appImage() string {
	exe, err := os.Executable()
	image, appDir := os.Getenv("APPIMAGE"), os.Getenv("APPDIR")
	if err != nil || image == "" || appDir == "" || !strings.HasPrefix(exe, appDir) {
		return ""
	}
	return image
}

// baseDir is where the default Wine prefix goes: the launcher's folder, or
// ~/.local/share/halflife-launcher for the AppImage.
func baseDir() string {
	if appImage() != "" {
		if share := os.Getenv("XDG_DATA_HOME"); filepath.IsAbs(share) {
			return filepath.Join(share, "halflife-launcher")
		}
		if home, err := os.UserHomeDir(); err == nil {
			return filepath.Join(home, ".local", "share", "halflife-launcher")
		}
	}
	exe, err := os.Executable()
	if err != nil {
		return "."
	}
	return filepath.Dir(exe)
}

// dataDir holds config.json and banner.png: the launcher's folder, or
// ~/.config/halflife-launcher for the AppImage.
func dataDir() string {
	if appImage() != "" {
		if dir, err := os.UserConfigDir(); err == nil {
			return filepath.Join(dir, "halflife-launcher")
		}
	}
	return baseDir()
}

// importOld copies settings left beside the AppImage into dir, once.
// Files already in dir are never replaced.
func importOld(dir string) {
	image := appImage()
	if image == "" {
		return
	}
	for _, name := range []string{"config.json", "banner.png"} {
		data, err := os.ReadFile(filepath.Join(filepath.Dir(image), name))
		if err != nil || os.MkdirAll(dir, 0o755) != nil {
			continue
		}
		f, err := os.OpenFile(filepath.Join(dir, name), os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o644)
		if err != nil {
			continue // already there
		}
		f.Write(data)
		f.Close()
	}
}
