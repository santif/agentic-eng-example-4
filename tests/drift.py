"""Each mutation must fail for its expected reason in a disposable copy."""

import hashlib
import json
import runpy
import shutil
import subprocess
import sys
import tempfile
import tomllib
from contextlib import chdir
from pathlib import Path

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    for directory in [
        "kb",
        "contracts",
        "services",
        "app",
        "tests",
        "kit",
        "infra",
        "docs",
    ]:
        shutil.copytree(
            directory,
            root / directory,
            ignore=shutil.ignore_patterns(
                *(["storage"] if directory == "app" else []),
                "target",
                "node_modules",
                "__pycache__",
                ".env",
                "bundle.js",
            ),
        )
    for file in [
        "project.toml",
        "AGENTS.md",
        "README.md",
        "Cargo.toml",
        "Cargo.lock",
        "Makefile",
        "compose.yaml",
    ]:
        shutil.copy(file, root)

    # A source module named storage is evidence. Only the runtime directory is disposable.
    with chdir(root):
        digest = runpy.run_path("kit/check.py")["digest"]
        settings = tomllib.loads(Path("project.toml").read_text())["project"]
        before = digest(settings)
        runtime = Path("app/storage")
        runtime.mkdir(exist_ok=True)
        (runtime / "example").write_text("runtime data")
        assert before == digest(settings)
        source = Path("services/fulfillment/infra/src/storage/tests.rs")
        original = source.read_bytes()
        source.write_bytes(original + b" ")
        assert before != digest(settings)
        source.write_bytes(original)

    def check():
        return subprocess.run(
            [sys.executable, "kit/check.py", "trace"],
            cwd=root,
            capture_output=True,
            check=False,
            text=True,
        )

    clean = check()
    assert clean.returncode == 0, clean.stderr

    def mutate(pattern, original, changed, expected):
        (file,) = root.glob(pattern)
        src = file.read_text()
        assert original in src, pattern
        try:
            file.write_text(src.replace(original, changed, 1))
            checked = check()
            assert checked.returncode != 0 and expected in checked.stderr, (
                pattern,
                checked.stderr,
            )
        finally:
            file.write_text(src)

    mutate("kb/rules/br-005*.md", "| 810 | 5.65 |", "| 810 | 5.64 |", "Example changed")
    mutate("kb/reactions/r-001*.md", "[EV-003 ·", "[EV-099 ·", "Link mismatch")
    mutate(
        "kb/decisions/adr-002*.md",
        'x-spec-owner: "Shared"',
        'x-spec-owner: "Other"',
        "Owner mismatch",
    )
    mutate("kb/references/ac-001.py", "600000", "600001", "Changed computation")
    mutate(
        "kb/computations/ac-001*.md",
        "runtime: python",
        "runtime: other",
        "Invalid computation",
    )
    mutate(
        "services/sales/domain/Cargo.toml",
        "[dependencies]",
        '[dependencies]\nforeign={path="../../../services/fulfillment/domain"}',
        "Cross-context dependency",
    )
    mutate(
        "services/sales/domain/src/lib.rs",
        "fn receipts(",
        "fn removed_receipt(",
        "Missing test",
    )
    mutate(
        "services/sales/application/Cargo.toml",
        "[dependencies]",
        '[dependencies]\nsqlx="0.8"',
        "Infrastructure in application",
    )
    mutate(
        "app/src/web.rs",
        "fn routes",
        "fn routes /* sqlx */",
        "Database handle outside infrastructure",
    )
    mutate(
        "services/sales/domain/Cargo.toml",
        "[dependencies]",
        '[dependencies]\nmessages={path="../../messages"}',
        "Impure manifest",
    )
    mutate(
        "services/sales/domain/src/workflows/answer.rs",
        "fn answer_weight_proposal(",
        "fn missing_decision(",
        "Missing symbol",
    )
    mutate(
        "services/kernel/Cargo.toml",
        "[dependencies]",
        '[dependencies]\ndb={package="sqlx",version="0.8"}',
        "Unexpected dependency sqlx in kernel",
    )
    mutate(
        "services/ports/Cargo.toml",
        "[dependencies]",
        '[target.\'cfg(unix)\'.dependencies]\nforeign={path="../sales/domain"}\n[dependencies]',
        "Unexpected dependency sales-domain in ports",
    )
    mutate(
        "services/messages/src/lib.rs",
        "mod validation;",
        "mod validation;\nuse std::time::Instant;",
        "Forbidden effect",
    )
    # Simulate the approval transition on a throwaway copy only.
    cli = Path("target/debug/specctl").resolve()
    (concept,) = root.glob("kb/requirements/fr-008*.md")
    original = concept.read_bytes()

    def stamp(digest):
        return subprocess.run(
            [cli, "kb", "stamp", "human:fixture", concept, digest],
            cwd=root,
            capture_output=True,
            check=False,
            text=True,
        )

    assert stamp("0" * 64).returncode != 0 and concept.read_bytes() == original
    stamped = stamp(hashlib.sha256(original).hexdigest())
    assert stamped.returncode == 0, stamped.stderr
    approved = check()
    assert approved.returncode == 0, approved.stderr
    concept.write_text(concept.read_text() + "\nChanged after approval.\n")
    assert "Approval invalidated by edit" in check().stderr
    concept.write_bytes(original)
    (root / "contracts/openapi.json").unlink()
    assert "Missing evidence" in check().stderr
    receipt = json.loads(
        subprocess.check_output(
            [sys.executable, "kb/references/execute.py", "AC-004", "810"], cwd=root
        )
    )
    assert receipt["result"] == "5.65"
    for key, value in [("artifact", "00"), ("value", "750"), ("result", "5.64")]:
        result = subprocess.run(
            [sys.executable, "kb/references/verify.py"],
            cwd=root,
            input=json.dumps({**receipt, key: value}),
            capture_output=True,
            check=False,
            text=True,
        )
        assert result.returncode and json.loads(result.stdout) == {"ok": False}
    print(
        "Fifteen structural mutations plus stale approvals and three altered receipts were rejected"
    )
