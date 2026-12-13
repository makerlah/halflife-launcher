// Updating the AppImage from the project's GitHub releases.
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

// version is set by build-appimage.sh. "dev" builds never look for updates.
var version = "dev"

const (
	releaseURL = "https://api.github.com/repos/makerlah/halflife-launcher/releases/latest"
	assetName  = "halflife-launcher-x86_64.AppImage"
)

type release struct {
	Tag    string `json:"tag_name"`
	Assets []struct {
		Name   string `json:"name"`
		URL    string `json:"browser_download_url"`
		Digest string `json:"digest"` // "sha256:<hex>"
	} `json:"assets"`
}

// latestRelease returns the newest release's tag, download link and checksum.
func latestRelease(url string) (tag, link, digest string, err error) {
	client := http.Client{Timeout: 10 * time.Second}
	resp, err := client.Get(url)
	if err != nil {
		return "", "", "", err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return "", "", "", fmt.Errorf("update check: %s", resp.Status)
	}
	var r release
	if err := json.NewDecoder(resp.Body).Decode(&r); err != nil {
		return "", "", "", err
	}
	for _, a := range r.Assets {
		if a.Name == assetName {
			return r.Tag, a.URL, a.Digest, nil
		}
	}
	return "", "", "", errors.New("the latest release has no AppImage")
}

// parseVersion reads "v1.2.3".
func parseVersion(s string) (v [3]int, ok bool) {
	parts := strings.Split(strings.TrimPrefix(s, "v"), ".")
	if len(parts) != 3 {
		return v, false
	}
	for i, p := range parts {
		n, err := strconv.Atoi(p)
		if err != nil || n < 0 {
			return v, false
		}
		v[i] = n
	}
	return v, true
}

// newer reports whether version a is later than version b.
func newer(a, b string) bool {
	x, okA := parseVersion(a)
	y, okB := parseVersion(b)
	if !okA || !okB {
		return false
	}
	for i := range x {
		if x[i] != y[i] {
			return x[i] > y[i]
		}
	}
	return false
}

// replaceWith downloads link over target. target is only touched once the
// whole download matches its checksum.
func replaceWith(target, link, digest string) error {
	want, ok := strings.CutPrefix(digest, "sha256:")
	if !ok {
		return errors.New("the release has no checksum")
	}
	if real, err := filepath.EvalSymlinks(target); err == nil {
		target = real
	}
	client := http.Client{Timeout: 10 * time.Minute}
	resp, err := client.Get(link)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return fmt.Errorf("download: %s", resp.Status)
	}
	tmp, err := os.CreateTemp(filepath.Dir(target), ".update-*")
	if err != nil {
		return err
	}
	defer os.Remove(tmp.Name()) // does nothing after the rename
	defer tmp.Close()
	sum := sha256.New()
	if _, err := io.Copy(io.MultiWriter(tmp, sum), resp.Body); err != nil {
		return err
	}
	if hex.EncodeToString(sum.Sum(nil)) != want {
		return errors.New("download is damaged, try again")
	}
	if err := tmp.Chmod(0o755); err != nil {
		return err
	}
	if err := tmp.Close(); err != nil {
		return err
	}
	// The running copy keeps the old file until it is closed.
	return os.Rename(tmp.Name(), target)
}
