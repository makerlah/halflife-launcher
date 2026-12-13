// Starting games directly from their saved settings.
package main

import (
	"errors"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
)

// splitArgs splits launch options on spaces, keeping "quoted parts" together.
func splitArgs(s string) ([]string, error) {
	var args []string
	var cur strings.Builder
	var quote rune
	started := false
	for _, r := range s {
		switch {
		case quote != 0:
			if r == quote {
				quote = 0
			} else {
				cur.WriteRune(r)
			}
		case r == '"' || r == '\'':
			quote, started = r, true
		case r == ' ' || r == '\t':
			if started {
				args = append(args, cur.String())
				cur.Reset()
				started = false
			}
		default:
			cur.WriteRune(r)
			started = true
		}
	}
	if quote != 0 {
		return nil, errors.New("unclosed quote in launch options")
	}
	if started {
		args = append(args, cur.String())
	}
	return args, nil
}

// command builds the process for a game. base is the launcher's folder.
func (c GameConfig) command(base, gameID string) (*exec.Cmd, error) {
	if err := c.check(); err != nil {
		return nil, err
	}
	args, err := splitArgs(c.Args)
	if err != nil {
		return nil, err
	}

	var cmd *exec.Cmd
	if runtime.GOOS == "windows" {
		if isBatch(c.Program) {
			cmd = batchCommand(c.Program, args)
		} else {
			cmd = exec.Command(c.Program, args...)
		}
	} else if c.Windows {
		umu, err := exec.LookPath("umu-run")
		if err != nil {
			return nil, errors.New("umu-run not found, install umu-launcher")
		}
		prefix := c.Prefix
		if prefix == "" {
			prefix = filepath.Join(base, "prefix")
		}
		if err := os.MkdirAll(prefix, 0o755); err != nil {
			return nil, err
		}
		run := []string{c.Program}
		if isBatch(c.Program) {
			// Batch files need the Windows command prompt. cmd.Dir is their
			// folder, so the bare file name is enough.
			run = []string{"cmd", "/c", filepath.Base(c.Program)}
		}
		cmd = exec.Command(umu, append(run, args...)...)
		cmd.Env = append(os.Environ(), "WINEPREFIX="+prefix, "GAMEID="+gameID)
	} else {
		info, err := os.Stat(c.Program)
		switch {
		case err != nil:
			return nil, err
		case info.Mode()&0o111 != 0 && runsDirectly(c.Program):
			cmd = exec.Command(c.Program, args...)
		case info.Mode()&0o111 != 0 || strings.HasSuffix(c.Program, ".sh"):
			// A script without a "#!" line: a terminal runs these, but the
			// kernel refuses to, so hand it to bash.
			cmd = exec.Command("bash", append([]string{c.Program}, args...)...)
		default:
			return nil, errors.New("not executable, run chmod +x on it")
		}
	}
	cmd.Dir = filepath.Dir(c.Program)
	return cmd, nil
}

// runsDirectly reports whether Linux can start the file by itself.
func runsDirectly(path string) bool {
	f, err := os.Open(path)
	if err != nil {
		return true // e.g. execute-only; let the kernel decide
	}
	defer f.Close()
	head := make([]byte, 4)
	n, _ := io.ReadFull(f, head)
	h := string(head[:n])
	return h == "\x7fELF" || strings.HasPrefix(h, "#!")
}

func lastLine(path string) string {
	data, err := os.ReadFile(path)
	if err != nil {
		return ""
	}
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	return lines[len(lines)-1]
}

// start runs cmd apart from the launcher, so the game survives it closing.
// Output goes to logPath.
func start(cmd *exec.Cmd, logPath string) error {
	if err := os.MkdirAll(filepath.Dir(logPath), 0o755); err != nil {
		return err
	}
	log, err := os.Create(logPath)
	if err != nil {
		return err
	}
	defer log.Close() // the child keeps its own handle

	cmd.Stdout, cmd.Stderr = log, log
	detach(cmd)
	return cmd.Start()
}
