// Per-game settings, stored in config.json.
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

type GameConfig struct {
	Windows  bool   `json:"windows"`
	Program  string `json:"program"` // .exe, .bat, .cmd or Linux executable
	Prefix   string `json:"prefix"`  // Wine prefix; empty = <launcher folder>/prefix
	Args     string `json:"args"`
	Bundled  bool   `json:"bundled,omitempty"`  // on "hl2": the episodes share its program
	Released bool   `json:"released,omitempty"` // on "hl3": show it in the menu
}

func loadConfig(path string) (map[string]GameConfig, error) {
	cfg := map[string]GameConfig{}
	data, err := os.ReadFile(path)
	if errors.Is(err, fs.ErrNotExist) {
		return cfg, nil
	}
	if err != nil {
		return cfg, err
	}
	return cfg, json.Unmarshal(data, &cfg)
}

func saveConfig(path string, cfg map[string]GameConfig) error {
	data, err := json.MarshalIndent(cfg, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(path, data, 0o644)
}

func expandHome(p string) string {
	p = strings.TrimSpace(p)
	if p == "~" || strings.HasPrefix(p, "~/") {
		if home, err := os.UserHomeDir(); err == nil {
			return home + p[1:]
		}
	}
	return p
}

// check tidies the paths and rejects settings that cannot work.
func (c *GameConfig) check() error {
	c.Program = expandHome(c.Program)
	c.Prefix = expandHome(c.Prefix)
	c.Args = strings.TrimSpace(c.Args)
	if !filepath.IsAbs(c.Program) {
		return errors.New("choose the game's program (full path)")
	}
	info, err := os.Stat(c.Program)
	if err != nil || info.IsDir() {
		return fmt.Errorf("not a file: %s", c.Program)
	}
	isWindowsFile := isBatch(c.Program) || strings.EqualFold(filepath.Ext(c.Program), ".exe")
	if runtime.GOOS == "windows" {
		if !isWindowsFile {
			return errors.New("choose an .exe or .bat file")
		}
		return nil
	}
	if c.Windows && !isWindowsFile {
		return errors.New("a Windows game needs an .exe or .bat file")
	}
	if !c.Windows && isWindowsFile {
		return errors.New("that is a Windows file, so choose Windows")
	}
	if runtime.GOOS != "windows" && c.Prefix != "" && !filepath.IsAbs(c.Prefix) {
		return errors.New("the Wine prefix must be a full path")
	}
	return nil
}

func isEpisode(key string) bool { return key == "ep1" || key == "ep2" }

// resolve returns the settings to launch a game with. In a bundled install the
// episodes use Half-Life 2's program and prefix, with their own launch options.
func resolve(cfg map[string]GameConfig, key, defaultArgs string) (GameConfig, bool) {
	own, ok := cfg[key]
	hl2, hasHL2 := cfg["hl2"]
	if !isEpisode(key) || !hasHL2 || !hl2.Bundled {
		return own, ok
	}
	if ok {
		defaultArgs = own.Args
	}
	hl2.Args = defaultArgs
	return hl2, true
}

func isBatch(path string) bool {
	ext := strings.ToLower(filepath.Ext(path))
	return ext == ".bat" || ext == ".cmd"
}
