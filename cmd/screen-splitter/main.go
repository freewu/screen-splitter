// Command screen-splitter is a lightweight cross-platform screen splitter that
// lives in the system tray, splits monitors into zones and snaps running
// application windows to fill those zones.
package main

import (
	"flag"
	"fmt"
	"io"
	"log"
	"os"
	"os/signal"
	"runtime"
	"sync"
	"syscall"
	"time"

	"github.com/bluefrog/screen-splitter/internal/app"
	"github.com/bluefrog/screen-splitter/internal/config"
	"github.com/bluefrog/screen-splitter/internal/model"
	"github.com/bluefrog/screen-splitter/internal/platform"
	"github.com/bluefrog/screen-splitter/internal/server"
	"github.com/bluefrog/screen-splitter/internal/tray"
)

func main() {
	showVersion := flag.Bool("version", false, "print version and exit")
	verbose := flag.Bool("v", false, "log diagnostics to stderr")
	dev := flag.Bool("dev", false, "development mode: verbose logs, open panel, print settings URL")
	flag.Parse()

	if *dev {
		*verbose = true
	}

	if *showVersion {
		fmt.Printf("screen-splitter %s\n", model.Version)
		return
	}
	if *verbose {
		log.SetOutput(os.Stderr)
	} else {
		log.SetOutput(io.Discard)
	}

	cfgPath := config.DefaultPath()
	_, statErr := os.Stat(cfgPath)
	firstRun := os.IsNotExist(statErr)

	store, err := config.Load(cfgPath)
	if err != nil {
		log.Printf("config load failed: %v", err)
	}

	backend := platform.New()
	a := app.New(store, backend)

	srv, err := server.New(a)
	if err != nil {
		log.Fatalf("failed to start settings server: %v", err)
	}
	srv.Start()
	defer srv.Close()
	log.Printf("settings server: %s", srv.BaseURL())
	if *dev {
		log.Printf("dev mode: %s/%s version=%s platform=%s", runtime.GOOS, runtime.GOARCH, model.Version, backend.Name())
		log.Printf("dev settings URL: %s", a.SettingsURL())
	}

	a.StartDragWatch()

	var quitOnce sync.Once
	quit := make(chan struct{})
	notifyQuit := func() {
		quitOnce.Do(func() { close(quit) })
	}

	// Also allow shutting down via Ctrl+C / SIGTERM when run from a terminal.
	sigCh := make(chan os.Signal, 1)
	signal.Notify(sigCh, os.Interrupt, syscall.SIGTERM)
	go func() {
		<-sigCh
		notifyQuit()
	}()

	tray.Run(tray.Callbacks{
		OnOpen: func() {
			if err := a.OpenSettings(); err != nil {
				log.Printf("failed to open settings: %v", err)
			}
		},
		OnQuit: notifyQuit,
		OnReady: func() {
			if firstRun || *dev {
				if os.Getenv("SCREEN_SPLITTER_NO_OPEN") != "" {
					return
				}
				go func() {
					time.Sleep(700 * time.Millisecond)
					if err := a.OpenSettings(); err != nil {
						log.Printf("failed to open settings: %v", err)
					}
				}()
			}
		},
	})

	<-quit
	_ = srv.Close()
}
