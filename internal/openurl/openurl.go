// Package openurl opens a URL in the system default browser.
package openurl

import (
	"errors"
	"os/exec"
	"runtime"
)

// Open launches the default browser for url. It does not wait for the browser.
func Open(url string) error {
	var cmd *exec.Cmd
	switch runtime.GOOS {
	case "windows":
		cmd = exec.Command("rundll32", "url.dll,FileProtocolHandler", url)
	case "darwin":
		cmd = exec.Command("open", url)
	default:
		cmd = exec.Command("xdg-open", url)
	}
	if err := cmd.Start(); err != nil {
		return err
	}
	go func() { _ = cmd.Wait() }()
	return nil
}

// ErrUnsupported is returned on platforms without a known URL opener.
var ErrUnsupported = errors.New("unsupported platform")
