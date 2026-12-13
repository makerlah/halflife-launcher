//go:build !windows

// Process details for Linux.
package main

import (
	"os/exec"
	"syscall"
)

// batchCommand is only used on Windows. Linux runs batch files through umu.
func batchCommand(path string, args []string) *exec.Cmd {
	return exec.Command(path, args...)
}

// detach puts the game in its own session, so it survives the launcher closing.
func detach(cmd *exec.Cmd) {
	cmd.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
}
