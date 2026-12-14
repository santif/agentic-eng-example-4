"""Prepare a local, human-readable review packet after automated evidence succeeds."""

import hashlib
import json
import sys
from pathlib import Path

folder = Path("target/evidence")
folder.mkdir(parents=True, exist_ok=True)
manifest = folder / "browser.json"
pending = folder / "started.sha256"


def fingerprint():
    digest = hashlib.sha256()
    paths = [
        Path(p)
        for p in (
            "Cargo.lock",
            "Cargo.toml",
            "Makefile",
            "package.json",
            "package-lock.json",
            "compose.yaml",
            "app/Cargo.toml",
        )
    ]
    for directory in (
        "app/src",
        "app/resources",
        "app/public",
        "app/tests",
        "services",
        "infra",
        "contracts",
    ):
        paths.extend(
            p
            for p in Path(directory).rglob("*")
            if p.is_file()
            and not p.name.startswith("bundle.")
            and "__pycache__" not in p.parts
        )
    paths.extend(Path("tests").glob("*.mjs"))
    for path in sorted(paths):
        digest.update(
            str(path).encode() + b"\0" + hashlib.sha256(path.read_bytes()).digest()
        )
    return digest.hexdigest()


if sys.argv[1:] == ["begin"]:
    pending.write_text(fingerprint())
    manifest.unlink(missing_ok=True)
    sys.exit(0)

notes = {
    "changed-price": "Review the current terms before accepting a change.",
    "mobile": "Check the estimated amount and per-line maximum.",
    "decision": "Compare the two possible amounts and the cost of silence.",
    "receipt": "Check the final amount against the accepted pack.",
    "catalogue": "Assess product density, labels and previous price.",
    "conflict": "Locate both prices, focus and the explicit reload action.",
    "picking": "Identify the pending line and what the picker can still do.",
    "narrow-shopper": "Inspect wrapped product names and search results.",
    "narrow-editor": "Inspect field labels and controls on a narrow display.",
}
captures = {
    name: hashlib.sha256((folder / (name + ".png")).read_bytes()).hexdigest()
    for name in notes
}
observed = {"runtime_sha256": fingerprint(), "captures": captures}
if sys.argv[1:] == ["finish"]:
    if pending.read_text() != observed["runtime_sha256"]:
        raise SystemExit("Runtime or browser tests changed during the live run")
    manifest.write_text(json.dumps(observed, indent=2) + "\n")
    pending.unlink()
    sys.exit(0)
if (
    pending.exists()
    or not manifest.is_file()
    or observed != json.loads(manifest.read_text())
):
    raise SystemExit(
        "Incomplete run or stale captures. Repeat make verify-live on an isolated stack."
    )
receipt = json.loads(Path("target/receipts/local.json").read_text())
lines = [
    "# The Shop · local acceptance",
    "",
    "Review the [acceptance criteria](../../docs/acceptance.md) and [knowledge revisions](knowledge.md). Human decisions remain pending.",
    "",
    "Deterministic receipt source SHA-256 `" + receipt["source_sha256"] + "`",
    "",
    "Browser run source SHA-256 `" + observed["runtime_sha256"] + "`",
    "",
]
for name, note in notes.items():
    file = folder / (name + ".png")
    content = file.read_bytes()
    if not content.startswith(bytes.fromhex("89504e470d0a1a0a")):
        raise SystemExit("Missing capture " + name)
    lines += [
        f"## {name.replace('-', ' ').title()}",
        "",
        note,
        "",
        f"![{name}]({file.name})",
        "",
        "SHA-256 `" + hashlib.sha256(content).hexdigest() + "`",
        "",
    ]
(folder / "review.md").write_text("\n".join(lines))
print("Prepared local review packet with", len(notes), "screen captures")

rows = json.loads(Path("target/traceability.json").read_text())
knowledge = [
    "# Knowledge revisions for review",
    "",
    "Open the linked concept before deciding. Each digest identifies the complete Markdown file, including the current editorial state. A decision applies only to the listed revision. See the [verification procedure](../../docs/engineering.md#human-verification).",
    "",
]
for owner in sorted({row["owner"] for row in rows.values()}):
    knowledge += [
        "## " + owner,
        "",
        "| Document | Status | File SHA-256 |",
        "| --- | --- | --- |",
    ]
    for code, row in rows.items():
        if row["owner"] != owner:
            continue
        path = Path(row["document"])
        source = path.read_bytes()
        header = source.decode().split("---\n", 2)[1].splitlines()
        title = json.loads(
            next(line[7:] for line in header if line.startswith("title: "))
        )
        status = next(line[8:] for line in header if line.startswith("status: "))
        sha = hashlib.sha256(source).hexdigest()
        knowledge.append(f"| [{code} · {title}](../../{path}) | {status} | `{sha}` |")
    knowledge.append("")
(folder / "knowledge.md").write_text("\n".join(knowledge))
print("Indexed", len(rows), "individual revisions for editorial review")
