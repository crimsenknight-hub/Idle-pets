#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
guide="$root/docs/guide"
out=${1:-"$guide/Pitterpat-Setup-Guide.pdf"}
chrome=${CHROME:-}
if [ -z "$chrome" ]; then
  for candidate in google-chrome google-chrome-stable chromium chromium-browser chrome; do
    if command -v "$candidate" >/dev/null 2>&1; then
      chrome=$candidate
      break
    fi
  done
fi
if [ -z "$chrome" ]; then
  echo "need Chrome or Chromium on PATH, or set CHROME" >&2
  exit 1
fi
profile=$(mktemp -d "${TMPDIR:-/tmp}/pitterpat-guide-pdf.XXXXXX")
trap 'rm -rf "$profile"' EXIT
timeout 25 "$chrome" --headless=new --no-sandbox --disable-gpu --user-data-dir="$profile" --no-pdf-header-footer --print-to-pdf="$out" "file://$guide/index.html" || true
if [ ! -s "$out" ]; then
  echo "pdf was not written" >&2
  exit 1
fi
echo "$out"
