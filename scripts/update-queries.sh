#!/bin/sh
# Writes the highlighting from a tree-sitter-hark checkout, in Zed's names.
#
# Usage: scripts/update-queries.sh ../tree-sitter-hark
set -eu
queries=$(cd "$1/queries" && pwd)
cd "$(dirname "$0")/../languages/hark"

sed -E '
  s/@string\.regexp/@string.regex/
  s/@variable\.builtin/@variable.special/
  s/@character\.special/@string.special/
' "$queries/highlights.scm" > highlights.scm
cp "$queries/injections.scm" injections.scm
