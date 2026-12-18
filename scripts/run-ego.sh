#!/bin/sh
# Runs a browser script with ego-browser, telling it where to write: sh scripts/run-ego.sh <script.mjs> <output dir>
# (ego-browser evaluates piped scripts without a file URL, so the output folder is substituted here)
set -e
OUT="$(cd "$2" && pwd)/"
sed "s#__OUT__#$OUT#" "$1" | ego-browser nodejs
