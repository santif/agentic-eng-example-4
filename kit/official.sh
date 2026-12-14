#!/usr/bin/env bash
# Fetch only the pinned upstream checker. No bundle content leaves this machine.
set -euo pipefail
cache=target/okf-upstream
mkdir -p "$cache"
rev=dfef2d1572aba0f9a1b7d305f6cf02836b62cce1
file="$cache/$rev.py"
digest=7f92df7d6a2118a5b7e5c388aa97de48f6ad31b942abc9e2fc7d344830661f49
if [[ ! -f $file ]]; then
    curl -fsSL "https://raw.githubusercontent.com/open-knowledge-format/open-knowledge-format/$rev/skills/okf-generate/scripts/validate.py" -o "$file"
fi
echo "$digest  $file" | sha256sum -c -
uv run --no-project --with pyyaml==6.0.4 python "$file" "$1" --strict
