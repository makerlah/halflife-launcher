// The Options > Configure games window.
package main

import (
	"fmt"
	"path/filepath"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/storage"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

const (
	typeWindows = "Windows (.exe / .bat)"
	typeLinux   = "Linux"
)

func showConfigure(a fyne.App, base string) fyne.Window {
	w := a.NewWindow("Configure games")
	cfgPath := filepath.Join(dataDir(), "config.json")
	cfg, loadErr := loadConfig(cfgPath)

	var titles []string
	var pages []fyne.CanvasObject
	var savers []func() error

	bundle1 := widget.NewCheck("Are Half-Life, Opposing Force and Blue Shift bundled together?", nil)
	bundle1.SetChecked(cfg["hl1"].Bundled)
	bundle := widget.NewCheck("Are Half-Life 2, Episode One and Episode Two bundled together?", nil)
	bundle.SetChecked(cfg["hl2"].Bundled)
	released := widget.NewCheck("Half-Life 3 has been released", nil)
	released.SetChecked(cfg["hl3"].Released)

	// isShared reports whether a game uses another game's program.
	isShared := func(key string) bool {
		return bundleOf(key) == "hl1" && bundle1.Checked || bundleOf(key) == "hl2" && bundle.Checked
	}

	for _, g := range games {
		g := g
		old, configured := cfg[g.Key]
		if !configured {
			old = GameConfig{Windows: true, Args: g.Args}
		}

		program := widget.NewEntry()
		program.SetText(old.Program)
		program.SetPlaceHolder("Full path to the game's program")
		prefix := widget.NewEntry()
		prefix.SetText(old.Prefix)
		prefix.SetPlaceHolder("Empty = " + filepath.Join(base, "prefix"))
		args := widget.NewEntry()
		args.SetText(old.Args)

		kind := widget.NewRadioGroup([]string{typeWindows, typeLinux}, nil)
		kind.Horizontal = true
		kind.Required = true

		// startAt opens a file dialog near the current value.
		startAt := func(d *dialog.FileDialog, dir string) {
			if uri, err := storage.ListerForURI(storage.NewFileURI(dir)); err == nil {
				d.SetLocation(uri)
			}
			d.Resize(fyne.NewSize(680, 460))
			d.Show()
		}

		pickProgram := widget.NewButton("Browse", func() {
			d := dialog.NewFileOpen(func(f fyne.URIReadCloser, err error) {
				if err != nil || f == nil {
					return
				}
				defer f.Close()
				path := f.URI().Path()
				program.SetText(path)
				// Set the type to match the file that was picked.
				if isBatch(path) || strings.EqualFold(filepath.Ext(path), ".exe") {
					kind.SetSelected(typeWindows)
				} else {
					kind.SetSelected(typeLinux)
				}
			}, w)
			dir := expandHome("~")
			if program.Text != "" {
				dir = filepath.Dir(expandHome(program.Text))
			}
			startAt(d, dir)
		})
		pickPrefix := widget.NewButton("Browse", func() {
			d := dialog.NewFolderOpen(func(u fyne.ListableURI, err error) {
				if err != nil || u == nil {
					return
				}
				prefix.SetText(u.Path())
			}, w)
			dir := base
			if prefix.Text != "" {
				dir = expandHome(prefix.Text)
			}
			startAt(d, dir)
		})

		// The Wine prefix only matters for Windows games.
		refresh := func() {
			if kind.Selected == typeWindows {
				prefix.Enable()
				pickPrefix.Enable()
			} else {
				prefix.Disable()
				pickPrefix.Disable()
			}
		}
		shared := func() bool { return isShared(g.Key) }
		kind.OnChanged = func(string) { refresh() }
		if old.Windows {
			kind.SetSelected(typeWindows)
		} else {
			kind.SetSelected(typeLinux)
		}

		form := widget.NewForm(
			widget.NewFormItem("Type", kind),
			widget.NewFormItem("Program", container.NewBorder(nil, nil, nil, pickProgram, program)),
			widget.NewFormItem("Wine prefix", container.NewBorder(nil, nil, nil, pickPrefix, prefix)),
			widget.NewFormItem("Launch options", args),
		)
		titles = append(titles, g.Title)
		pages = append(pages, form)

		savers = append(savers, func() error {
			now := GameConfig{
				Windows:  kind.Selected == typeWindows,
				Program:  program.Text,
				Prefix:   prefix.Text,
				Args:     args.Text,
				Bundled:  g.Key == "hl1" && bundle1.Checked || g.Key == "hl2" && bundle.Checked,
				Released: g.Key == "hl3" && released.Checked,
			}
			// Leave untouched games alone.
			if strings.TrimSpace(now.Program) == "" && !configured && !now.Bundled && !now.Released {
				// A bundled add-on may still have its own launch options.
				if !shared() || now.Args == g.Args {
					return nil
				}
			}
			if configured && now == old {
				return nil
			}
			// Half-Life 3 can be shown before its program is chosen.
			pending := g.Key == "hl3" && strings.TrimSpace(now.Program) == ""
			if !shared() && !pending {
				if err := now.check(); err != nil {
					return fmt.Errorf("%s: %w", g.Title, err)
				}
			}
			cfg[g.Key] = now
			if err := saveConfig(cfgPath, cfg); err != nil {
				return err
			}
			old, configured = now, true
			return nil
		})
	}

	stack := container.NewStack(pages...)

	// The game list is a menu, so that entries can be grayed out.
	var picker *widget.Button
	current, hl2 := 0, 0
	show := func(n int) {
		current = n
		for i := range pages {
			if i == n {
				pages[i].Show()
			} else {
				pages[i].Hide()
			}
		}
		picker.SetText(titles[n])
	}
	picker = widget.NewButtonWithIcon("", theme.MenuDropDownIcon(), func() {
		var items []*fyne.MenuItem
		for i, title := range titles {
			i := i
			item := fyne.NewMenuItem(title, func() { show(i) })
			item.Disabled = isShared(games[i].Key) ||
				!released.Checked && games[i].Key == "hl3"
			items = append(items, item)
		}
		menu := widget.NewPopUpMenu(fyne.NewMenu("", items...), w.Canvas())
		pos := a.Driver().AbsolutePositionForObject(picker)
		menu.ShowAtPosition(pos.AddXY(0, picker.Size().Height))
		menu.Resize(fyne.NewSize(picker.Size().Width, menu.MinSize().Height))
	})
	picker.Alignment = widget.ButtonAlignLeading
	picker.IconPlacement = widget.ButtonIconTrailingText
	show(0)

	for i, g := range games {
		if g.Key == "hl2" {
			hl2 = i
		}
	}
	bundle.OnChanged = func(on bool) {
		// Don't stay on a page that has just been grayed out.
		if on && isEpisode(games[current].Key) {
			show(hl2)
		}
	}
	bundle1.OnChanged = func(on bool) {
		if on && bundleOf(games[current].Key) == "hl1" {
			show(0) // Half-Life
		}
	}

	released.OnChanged = func(on bool) {
		if !on && games[current].Key == "hl3" {
			show(hl2)
		}
	}

	save := widget.NewButton("Save", func() {
		for _, s := range savers {
			if err := s(); err != nil {
				dialog.ShowError(err, w)
				return
			}
		}
		w.Close()
	})
	save.Importance = widget.HighImportance

	// The version sits small and quiet in the bottom left corner.
	number := canvas.NewText("Version "+version, theme.Color(theme.ColorNameDisabled))
	number.TextSize = 11

	w.SetContent(container.NewPadded(container.NewBorder(
		container.NewVBox(bundle1, bundle, released, picker), container.NewBorder(nil, nil, container.NewCenter(number), save), nil, nil, stack)))
	w.Resize(fyne.NewSize(720, 500))
	w.Show()
	if loadErr != nil {
		dialog.ShowError(fmt.Errorf("could not read config.json: %w", loadErr), w)
	}
	return w
}
