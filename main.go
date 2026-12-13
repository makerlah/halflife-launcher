// Half-Life launcher: one button per game.
package main

import (
	_ "embed"
	"image/color"
	"os"
	"path/filepath"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/layout"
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
	{"Half-Life 3", "hl3", "", "umu-default"}, // hidden until ticked in settings
}

//go:embed "half life banner.png"
var defaultBanner []byte

// Colours and shapes taken from the banner.
var (
	bannerBlack = color.NRGBA{0x00, 0x01, 0x05, 0xff}
	orange      = color.NRGBA{0xf5, 0x7a, 0x28, 0xff}
	silver      = color.NRGBA{0xc8, 0xca, 0xd0, 0xff}
	steel       = color.NRGBA{0x14, 0x15, 0x1b, 0xff}
	edge        = color.NRGBA{0x2c, 0x2e, 0x38, 0xff}
)

type darkTheme struct{ fyne.Theme }

func (t darkTheme) Color(n fyne.ThemeColorName, _ fyne.ThemeVariant) color.Color {
	switch n {
	case theme.ColorNameBackground:
		return bannerBlack
	case theme.ColorNameButton, theme.ColorNameInputBackground,
		theme.ColorNameMenuBackground, theme.ColorNameOverlayBackground:
		return steel
	case theme.ColorNameInputBorder, theme.ColorNameSeparator:
		return edge
	case theme.ColorNameForeground:
		return silver
	case theme.ColorNamePrimary:
		return orange
	case theme.ColorNameHover:
		return color.NRGBA{0xf5, 0x7a, 0x28, 0x45}
	case theme.ColorNamePressed, theme.ColorNameFocus:
		return color.NRGBA{0xf5, 0x7a, 0x28, 0x70}
	}
	return t.Theme.Color(n, theme.VariantDark)
}

func (t darkTheme) Size(n fyne.ThemeSizeName) float32 {
	switch n {
	case theme.SizeNameInputRadius:
		return 2 // square corners, like the logo
	case theme.SizeNameInnerPadding:
		return 10
	case theme.SizeNameText:
		return 15
	}
	return t.Theme.Size(n)
}

// Headings shown above the game with this key.
var sections = map[string]string{
	"hl1":  "HALF-LIFE",
	"hl2":  "HALF-LIFE 2",
	"alyx": "HALF-LIFE: ALYX",
	"hl3":  "HALF-LIFE 3",
}

// heading is a small orange title followed by a thin line.
func heading(title string) fyne.CanvasObject {
	text := canvas.NewText(title, orange)
	text.TextSize = 12
	text.TextStyle = fyne.TextStyle{Bold: true}
	line := canvas.NewRectangle(edge)
	line.SetMinSize(fyne.NewSize(0, 1))
	return container.NewBorder(nil, nil, text, nil,
		container.NewVBox(layout.NewSpacer(), line, layout.NewSpacer()))
}

func main() {
	base := baseDir()
	data := dataDir()
	importOld(data)
	cache, err := os.UserCacheDir()
	if err != nil {
		cache = os.TempDir()
	}

	a := app.NewWithID("local.halflife.launcher")
	a.Settings().SetTheme(darkTheme{theme.DefaultTheme()})
	w := a.NewWindow("Half-Life Launcher")
	w.SetMaster()

	var applySettings func()  // set once the buttons exist
	var configure fyne.Window // only one at a time
	openConfigure := func() {
		if configure != nil {
			configure.RequestFocus()
			return
		}
		configure = showConfigure(a, base)
		configure.SetOnClosed(func() {
			configure = nil
			applySettings()
		})
	}
	options := widget.NewButtonWithIcon("", theme.SettingsIcon(), openConfigure)
	options.Importance = widget.LowImportance

	// Banner: your own banner.png if present, otherwise the built-in one.
	banner := canvas.NewImageFromResource(fyne.NewStaticResource("banner.png", defaultBanner))
	bannerPath := filepath.Join(data, "banner.png")
	if _, err := os.Stat(bannerPath); err == nil {
		banner = canvas.NewImageFromFile(bannerPath)
	}
	banner.FillMode = canvas.ImageFillContain
	banner.SetMinSize(fyne.NewSize(480, 66)) // full width, in the banner's shape

	status := widget.NewLabel("") // only used for messages
	status.Alignment = fyne.TextAlignCenter
	status.Truncation = fyne.TextTruncateEllipsis

	list := container.NewVBox()
	addOns := map[*widget.Button]string{} // button: game it can be bundled with
	var hl3 []fyne.CanvasObject           // its heading and button
	for _, g := range games {
		g := g
		if title, ok := sections[g.Key]; ok {
			head := heading(title)
			list.Add(head)
			if g.Key == "hl3" {
				hl3 = append(hl3, head)
			}
		}
		var button *widget.Button
		button = widget.NewButton(strings.ToUpper(g.Title), func() {
			// Read fresh each time, so saved changes apply at once.
			cfg, err := loadConfig(filepath.Join(data, "config.json"))
			if err != nil {
				status.SetText("Bad config.json: " + err.Error())
				return
			}
			game, ok := resolve(cfg, g.Key, g.Args)
			if !ok {
				status.SetText("Not set up: click the gear")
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
					status.SetText("")
				})
			}()
		})
		button.Alignment = widget.ButtonAlignLeading
		list.Add(button)
		if main := bundleOf(g.Key); main != "" {
			addOns[button] = main
		}
		if g.Key == "hl3" {
			hl3 = append(hl3, button)
		}
	}

	// Shown only when a newer release exists.
	update := widget.NewButton("", nil)
	update.Importance = widget.HighImportance
	update.Hide()
	list.Add(update)

	// The banner runs edge to edge; everything else is inset.
	footer := container.NewBorder(nil, nil, nil, options, status)
	menu := container.New(layout.NewCustomPaddedLayout(8, 8, 16, 16),
		container.NewVBox(list, footer))
	top := container.New(layout.NewCustomPaddedLayout(12, 0, 0, 0),
		banner)

	w.SetPadded(false)
	w.SetContent(container.NewVBox(top, menu))
	w.SetFixedSize(true)

	// A bundled install has one button, so hide its expansions or episodes.
	// Half-Life 3 only shows once it is ticked as released.
	applySettings = func() {
		cfg, err := loadConfig(filepath.Join(data, "config.json"))
		if err != nil {
			status.SetText("Bad config.json: " + err.Error())
		}
		for button, main := range addOns {
			if cfg[main].Bundled {
				button.Hide()
			} else {
				button.Show()
			}
		}
		for _, item := range hl3 {
			if cfg["hl3"].Released {
				item.Show()
			} else {
				item.Hide()
			}
		}
		w.Resize(fyne.NewSize(480, 0)) // fit the window to the buttons
	}
	applySettings()

	if image := appImage(); image != "" && version != "dev" {
		go func() {
			tag, link, digest, err := latestRelease(releaseURL)
			if err != nil || !newer(tag, version) {
				return // offline or up to date: say nothing
			}
			fyne.Do(func() {
				update.SetText("UPDATE TO " + strings.ToUpper(tag))
				update.OnTapped = func() {
					update.Disable()
					status.SetText("Downloading " + tag + "...")
					go func() {
						err := replaceWith(image, link, digest)
						fyne.Do(func() {
							if err != nil {
								update.Enable()
								status.SetText(err.Error())
								return
							}
							update.SetText("RESTART TO FINISH")
							status.SetText("Updated to " + tag)
						})
					}()
				}
				update.Show()
				w.Resize(fyne.NewSize(480, 0))
			})
		}()
	}
	w.ShowAndRun()
}
