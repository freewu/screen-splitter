// Package config persists user settings as JSON.
package config

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"sync"

	"github.com/bluefrog/screen-splitter/internal/layout"
	"github.com/bluefrog/screen-splitter/internal/model"
)

// Config is the persisted application configuration.
type Config struct {
	Version    int                     `json:"version"`
	SnapOnDrag bool                    `json:"snapOnDrag"`
	Default    model.Layout            `json:"defaultLayout"`
	Monitors   map[string]model.Layout `json:"monitors,omitempty"`
	HideHint   bool                    `json:"hideHint,omitempty"`
}

// Store is a concurrency-safe config file handle.
type Store struct {
	mu   sync.RWMutex
	path string
	cfg  Config
}

// Default returns the built-in configuration.
func Default() Config {
	return Config{
		Version:    1,
		SnapOnDrag: true,
		Default:    layout.Default(),
		Monitors:   map[string]model.Layout{},
	}
}

// DefaultPath returns the platform-specific config file location.
func DefaultPath() string {
	dir, err := os.UserConfigDir()
	if err != nil || dir == "" {
		dir = "."
	}
	return filepath.Join(dir, "screen-splitter", "config.json")
}

// Load reads the config file, creating defaults when missing or invalid.
func Load(path string) (*Store, error) {
	s := &Store{path: path, cfg: Default()}
	data, err := os.ReadFile(path)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return s, nil
		}
		return s, err
	}
	cfg := Default()
	if err := json.Unmarshal(data, &cfg); err != nil {
		// Corrupt config: keep defaults, don't crash.
		return s, nil
	}
	def, err := layout.Normalize(cfg.Default)
	if err != nil {
		def = layout.Default()
	}
	cfg.Default = def
	if cfg.Monitors == nil {
		cfg.Monitors = map[string]model.Layout{}
	}
	for id, l := range cfg.Monitors {
		nl, err := layout.Normalize(l)
		if err != nil {
			delete(cfg.Monitors, id)
			continue
		}
		cfg.Monitors[id] = nl
	}
	if cfg.Version == 0 {
		cfg.Version = 1
	}
	s.cfg = cfg
	return s, nil
}

// Snapshot returns a copy of the current config.
func (s *Store) Snapshot() Config {
	s.mu.RLock()
	defer s.mu.RUnlock()
	out := s.cfg
	out.Monitors = make(map[string]model.Layout, len(s.cfg.Monitors))
	for k, v := range s.cfg.Monitors {
		out.Monitors[k] = v
	}
	return out
}

// Update mutates the config and persists it atomically.
func (s *Store) Update(fn func(cfg *Config) error) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	next := s.cfg
	next.Monitors = make(map[string]model.Layout, len(s.cfg.Monitors))
	for k, v := range s.cfg.Monitors {
		next.Monitors[k] = v
	}
	if err := fn(&next); err != nil {
		return err
	}
	if err := s.save(next); err != nil {
		return err
	}
	s.cfg = next
	return nil
}

func (s *Store) save(cfg Config) error {
	dir := filepath.Dir(s.path)
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	data, err := json.MarshalIndent(cfg, "", "  ")
	if err != nil {
		return err
	}
	data = append(data, '\n')
	tmp, err := os.CreateTemp(dir, "config-*.json")
	if err != nil {
		return err
	}
	tmpName := tmp.Name()
	if _, err := tmp.Write(data); err != nil {
		tmp.Close()
		os.Remove(tmpName)
		return err
	}
	if err := tmp.Close(); err != nil {
		os.Remove(tmpName)
		return err
	}
	if err := os.Rename(tmpName, s.path); err != nil {
		os.Remove(tmpName)
		return err
	}
	return nil
}

// Path returns the config file location.
func (s *Store) Path() string { return s.path }
