// Per-game settings, stored in config.json.
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

type GameConfig struct {
	Windows  bool   `json:"windows"`
	Program  string `json:"program"` // .exe, .bat, .cmd or Linux executable
	Prefix   string `json:"prefix"`  // Wine prefix; empty = <launcher folder>/prefix
	Args     string `json:"args"`
	Bundled  bool   `json:"bundled,omitempty"`  // on "hl1" or "hl2": its add-ons share the program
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
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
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
	if c.Windows && !isWindowsFile {
		return errors.New("a Windows game needs an .exe or .bat file")
	}
	if !c.Windows && isWindowsFile {
		return errors.New("that is a Windows file, so choose Windows")
	}
	if c.Prefix != "" && !filepath.IsAbs(c.Prefix) {
		return errors.New("the Wine prefix must be a full path")
	}
	return nil
}

func isEpisode(key string) bool { return key == "ep1" || key == "ep2" }

// bundleOf names the game whose program this one shares in a bundled install,
// or "" if it never shares one.
func bundleOf(key string) string {
	switch key {
	case "opfor", "blueshift":
		return "hl1"
	case "ep1", "ep2":
		return "hl2"
	}
	return ""
}

// resolve returns the settings to launch a game with. In a bundled install it
// uses the main game's program and prefix, with its own launch options.
func resolve(cfg map[string]GameConfig, key, defaultArgs string) (GameConfig, bool) {
	own, ok := cfg[key]
	main, hasMain := cfg[bundleOf(key)]
	if !hasMain || !main.Bundled {
		return own, ok
	}
	if ok {
		defaultArgs = own.Args
	}
	main.Args = defaultArgs
	return main, true
}

func isBatch(path string) bool {
	ext := strings.ToLower(filepath.Ext(path))
	return ext == ".bat" || ext == ".cmd"
}
