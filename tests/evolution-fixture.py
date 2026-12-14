"""Create a disposable, test-first exercise. Never export credentials, runtime data or the solution script."""

import shutil
import tempfile
from pathlib import Path

Path("tmp").mkdir(exist_ok=True)
dest = Path(tempfile.mkdtemp(prefix="evolution-", dir="tmp")).resolve()
for directory in (
    "app",
    "services",
    "kit",
    "kb",
    ".agents",
    "contracts",
    "tests",
    "docs",
    "infra",
):
    shutil.copytree(
        directory,
        dest / directory,
        symlinks=True,
        ignore=shutil.ignore_patterns(
            ".env*",
            "storage",
            "target",
            "node_modules",
            "__pycache__",
            "bundle.*",
            Path(__file__).name,
        ),
    )
for name in (
    "AGENTS.md",
    "README.md",
    "Cargo.toml",
    "Cargo.lock",
    "project.toml",
    "Makefile",
    "package.json",
    "package-lock.json",
    "compose.yaml",
):
    shutil.copy(name, dest)
for context in ("sales", "fulfillment"):
    path = dest / "services" / context / "domain/src/lib.rs"
    body = path.read_text()
    cap = "(if t.advance { 105 } else { 100 })"
    if context == "sales":
        body = body.replace(
            "q * 100 <= &t.requested * percent", "q <= &t.requested"
        ).replace("let percent =", "let _percent =")
        body = body.replace("amount(t, &most)", "amount(t, &t.requested)").replace(
            "let most =", "let _most ="
        )
    else:
        assert cap in body
    body = (
        body.replace(cap, "100")
        .replace("t.advance = advance && t.unit == Unit::Kg", "t.advance = false")
        .replace("Place { version, advance } =>", "Place { version, advance: _ } =>")
    )
    path.write_text(body)
market = dest / "app/resources/views/market.html"
market.write_text(
    "".join(
        line
        for line in market.read_text().splitlines(keepends=True)
        if "5%" not in line
    )
)
presenter = dest / "services/sales/application/src/lib.rs"
text = presenter.read_text()
start = text.index("let max =")
end = text.index("basket.push(", start)
presenter.write_text(
    text[:start] + "let max = cost.clone();\n            " + text[end:]
)
print(dest)
