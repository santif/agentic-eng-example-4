"""Check each contract's failure detection without touching the source tree."""

import shutil
import subprocess
import tempfile
from pathlib import Path

with tempfile.TemporaryDirectory(dir="target") as temp:
    root = Path(temp)
    for folder in ("contracts", "kb/integration-events", "services", "app/src", "app/resources/js"):
        shutil.copytree(folder, root / folder)
    (root / "tests").mkdir()
    shutil.copy("tests/contracts.mjs", root / "tests")

    def run():
        return subprocess.run(
            ["node", "tests/contracts.mjs"], cwd=root, capture_output=True, check=False
        )

    clean = run()
    assert clean.returncode == 0, clean.stderr
    probes = {
        "event-examples": ('"requested": "750"', '"requested": 750'),
        "openapi": ('"invalid_key"', '"unexpected_error"'),
        "examples": ('"advance": true', '"advance": "on"'),
        "events.schema": ('"OfferChanged"', '"UnknownEvent"'),
        "storage": ('"operation"', '"ignored"'),
        "refusals": ('"invalid_body"', '"invalid_unknown"'),
        "live.schema": ('"revision"', '"unexpected_counter"'),
    }
    for name, (old, new) in probes.items():
        f = root / "contracts" / (name + ".json")
        src = f.read_text()
        assert old in src, name
        try:
            f.write_text(src.replace(old, new, 1))
            assert run().returncode != 0, name
        finally:
            f.write_text(src)
    print("All seven contract mutations were detected")
