// Process details for Windows.
package main

import (
	"os/exec"
	"syscall"
)

// batchCommand runs a .bat or .cmd file. The command line is written by hand
// because cmd.exe does not follow the usual quoting rules.
func batchCommand(path string, args []string) *exec.Cmd {
	line := `cmd /s /c ""` + path + `"`
	for _, a := range args {
		line += " " + syscall.EscapeArg(a)
	}
	cmd := exec.Command("cmd")
	cmd.SysProcAttr = &syscall.SysProcAttr{CmdLine: line + `"`}
	return cmd
}

// detach keeps the game apart from the launcher.
func detach(cmd *exec.Cmd) {
	if cmd.SysProcAttr == nil {
		cmd.SysProcAttr = &syscall.SysProcAttr{}
	}
	cmd.SysProcAttr.CreationFlags |= syscall.CREATE_NEW_PROCESS_GROUP
}
