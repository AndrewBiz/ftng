#!/bin/sh
# Install ftng argv0 aliases as symlinks next to the ftng binary.
set -eu

if [ "$#" -gt 0 ]; then
    bin=$1
else
    bin=$(command -v ftng || true)
fi
if [ -z "${bin:-}" ] || [ ! -x "$bin" ]; then
    echo "usage: $0 /path/to/ftng" >&2
    exit 2
fi
dir=$(CDPATH= cd -- "$(dirname -- "$bin")" && pwd)
name=$(basename -- "$bin")
for alias in ftls ftstd phls phrename phmove phbackup phfixdto phfixfmd phgettags; do
    ln -sf "$name" "$dir/$alias"
done
printf 'aliases installed in %s\n' "$dir"
