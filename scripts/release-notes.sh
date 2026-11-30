#!/bin/sh
# Prints the CHANGELOG.md section of one version; fails unless it has both languages.
# Usage: scripts/release-notes.sh v2.1.0
awk -v version="${1#v}" '
  /^## / { inside = ($2 == version); next }
  inside {
    print
    if ($0 == "### English") lang = "en"
    else if ($0 == "### فارسی") lang = "fa"
    else if (/^- /) seen[lang] = 1
  }
  END { exit !(seen["en"] && seen["fa"]) }
' "$(dirname "$0")/../CHANGELOG.md"
