"""Bind feature scenarios to executable browser suites. This is a dispatcher, not a step interpreter."""

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

manifest = json.loads(Path("tests/scenarios.json").read_text())
found = set()
for root in ("tests/features", "app/resources/features"):
    for path in Path(root).rglob("*.feature"):
        for block in re.split(r"(?m)^\s*Scenario: ", path.read_text())[1:]:
            name = block.splitlines()[0]
            assert name not in found, name
            found.add(name)
            row = manifest[name]
            assert row["file"] == str(path)
            assert (
                row["sha256"] == hashlib.sha256(block.strip().encode()).hexdigest()
            ), "Changed scenario " + name
            assert Path("tests", row["suite"] + ".mjs").is_file()
            assert "node tests/" + row["suite"] + ".mjs" in Path("Makefile").read_text()
assert found == manifest.keys(), "Orphaned scenario mapping"
print("Verified", len(found), "scenario bindings")
if len(sys.argv) > 1:
    name = sys.argv[1]
    if name not in manifest:
        raise SystemExit("Use an exact scenario name from tests/scenarios.json")
    subprocess.run(["node", "tests/" + manifest[name]["suite"] + ".mjs"], check=True)
