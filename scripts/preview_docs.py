#!/usr/bin/env python3
"""Serve docs/ locally for previewing the static website.

Usage: python scripts/preview_docs.py [docs_dir] [port]
Set NO_BROWSER=1 to skip opening the default browser.
"""

import functools
import http.server
import os
import sys
import threading
import webbrowser


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


class Server(http.server.ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True


def open_browser(url):
    try:
        webbrowser.open(url)
    except Exception:
        pass


def main():
    root = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "docs")
    try:
        port = int(sys.argv[2]) if len(sys.argv) > 2 else 4173
    except ValueError:
        print("error: port must be a number", file=sys.stderr)
        return 2
    if not os.path.isdir(root):
        print(f"error: docs directory not found: {root}", file=sys.stderr)
        return 2

    handler = functools.partial(Handler, directory=root)
    try:
        server = Server(("127.0.0.1", port), handler)
    except OSError as exc:
        print(f"error: cannot listen on 127.0.0.1:{port}: {exc}", file=sys.stderr)
        return 1

    url = f"http://127.0.0.1:{port}/"
    print(f"Serving docs from {root}", flush=True)
    print(f"Preview: {url}  (Ctrl+C to stop)", flush=True)

    if os.environ.get("NO_BROWSER") != "1":
        threading.Timer(0.45, open_browser, args=(url,)).start()

    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.", flush=True)
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
