// Half-Life launcher: one button per game.
package main

import (
	"image/color"
	"os"
	"path/filepath"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

// Rename, reorder or add games here. Key names the game in config.json.
// Args are the default launch options; ID is the umu game id.
var games = []struct{ Title, Key, Args, ID string }{
	{"Half-Life", "hl1", "-game valve", "umu-70"},
	{"Opposing Force", "opfor", "-game gearbox", "umu-50"},
	{"Blue Shift", "blueshift", "-game bshift", "umu-130"},
	{"Half-Life 2", "hl2", "-game hl2", "umu-220"},
	{"Half-Life 2: Episode One", "ep1", "-game episodic", "umu-380"},
	{"Half-Life 2: Episode Two", "ep2", "-game ep2", "umu-420"},
	{"Half-Life: Alyx", "alyx", "", "umu-546560"},
}

type darkTheme struct{ fyne.Theme }

func (t darkTheme) Color(n fyne.ThemeColorName, _ fyne.ThemeVariant) color.Color {
	switch n {
	case theme.ColorNameBackground:
		return color.NRGBA{0x38, 0x38, 0x38, 0xff}
	case theme.ColorNameButton:
		return color.NRGBA{0x24, 0x24, 0x24, 0xff}
	case theme.ColorNameForeground:
		return color.NRGBA{0xb4, 0xb4, 0xb4, 0xff}
	case theme.ColorNamePrimary:
		return color.NRGBA{0xf5, 0x8a, 0x1f, 0xff}
	case theme.ColorNameHover:
		return color.NRGBA{0xf5, 0x8a, 0x1f, 0x40}
	case theme.ColorNameFocus:
		return color.NRGBA{0xf5, 0x8a, 0x1f, 0x60}
	}
	return t.Theme.Color(n, theme.VariantDark)
}

// baseDir is the folder the launcher is in.
func baseDir() string {
	exe, err := os.Executable()
	if err != nil {
		return "."
	}
	return filepath.Dir(exe)
}

func main() {
	base := baseDir()
	cache, err := os.UserCacheDir()
	if err != nil {
		cache = os.TempDir()
	}

	a := app.NewWithID("local.halflife.launcher")
	a.Settings().SetTheme(darkTheme{theme.DefaultTheme()})
	w := a.NewWindow("Half-Life Launcher")
	w.SetMaster()

	var applyBundled func()   // set once the buttons exist
	var configure fyne.Window // only one at a time
	openConfigure := func() {
		if configure != nil {
			configure.RequestFocus()
			return
		}
		configure = showConfigure(a, base)
		configure.SetOnClosed(func() {
			configure = nil
			applyBundled()
		})
	}
	options := widget.NewButtonWithIcon("Options", theme.SettingsIcon(), openConfigure)
	options.Importance = widget.LowImportance

	// Banner: your own banner.png if present, otherwise plain text.
	var banner fyne.CanvasObject
	bannerPath := filepath.Join(base, "banner.png")
	if _, err := os.Stat(bannerPath); err == nil {
		img := canvas.NewImageFromFile(bannerPath)
		img.FillMode = canvas.ImageFillContain
		banner = img
	} else {
		title := canvas.NewText("HALF-LIFE", color.White)
		title.TextSize = 36
		title.TextStyle = fyne.TextStyle{Bold: true}
		banner = container.NewCenter(title)
	}
	frame := canvas.NewRectangle(color.NRGBA{0x2b, 0x2b, 0x2b, 0xff})
	frame.SetMinSize(fyne.NewSize(310, 100))

	status := widget.NewLabel("Ready")
	status.Alignment = fyne.TextAlignCenter
	status.Truncation = fyne.TextTruncateEllipsis

	list := container.NewVBox(
		container.NewBorder(nil, nil, nil, options),
		container.NewStack(frame, banner),
	)
	var episodes []*widget.Button
	for _, g := range games {
		g := g
		var button *widget.Button
		button = widget.NewButton(g.Title, func() {
			// Read fresh each time, so saved changes apply at once.
			cfg, err := loadConfig(filepath.Join(base, "config.json"))
			if err != nil {
				status.SetText("Bad config.json: " + err.Error())
				return
			}
			game, ok := resolve(cfg, g.Key, g.Args)
			if !ok {
				status.SetText("Not set up: Options > Configure games")
				return
			}
			logPath := filepath.Join(cache, "halflife-launcher", g.Key+".log")
			cmd, err := game.command(base, g.ID)
			if err == nil {
				err = start(cmd, logPath)
			}
			if err != nil {
				status.SetText(err.Error())
				return
			}
			button.Disable() // no double launches while the game runs
			status.SetText("Launching " + g.Title + "...")
			go func() {
				err := cmd.Wait()
				fyne.Do(func() {
					button.Enable()
					if err != nil {
						msg := lastLine(logPath)
						if msg == "" {
							msg = err.Error()
						}
						status.SetText(msg)
						return
					}
					status.SetText("Ready")
				})
			}()
		})
		list.Add(button)
		if isEpisode(g.Key) {
			episodes = append(episodes, button)
		}
	}
	list.Add(status)

	w.SetContent(container.NewPadded(list))
	w.SetFixedSize(true)

	// A bundled install has one Half-Life 2 button, so hide the episodes.
	applyBundled = func() {
		cfg, err := loadConfig(filepath.Join(base, "config.json"))
		if err != nil {
			status.SetText("Bad config.json: " + err.Error())
		}
		for _, button := range episodes {
			if cfg["hl2"].Bundled {
				button.Hide()
			} else {
				button.Show()
			}
		}
		w.Resize(fyne.NewSize(338, 0)) // fit the window to the buttons
	}
	applyBundled()
	w.ShowAndRun()
}
