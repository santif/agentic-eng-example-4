"""Check each contract's failure detection without touching the source tree."""

import json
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
    # An accidental document column must fail even if the contract is edited in tandem.
    migration = root / "services/sales/infra/migrations/001.sql"
    contract = root / "contracts/storage.json"
    migration.write_text(
        migration.read_text().replace(
            "    customer text PRIMARY KEY,",
            "    customer text PRIMARY KEY,\n    state jsonb NOT NULL,",
            1,
        )
    )
    spec = json.loads(contract.read_text())
    spec["sales"]["baskets"]["columns"]["state"] = "jsonb"
    contract.write_text(json.dumps(spec))
    bad = run()
    assert bad.returncode != 0 and b"baskets.state" in bad.stderr, bad.stderr
    print("All seven contract mutations and a forbidden document column were detected")
