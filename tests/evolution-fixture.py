"""Create a disposable, test-first exercise. Never export credentials, runtime data or the solution script."""

import sys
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
            *(["storage"] if directory == "app" else []),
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


def patch(relative, before, after, expected=1):
    path = dest / relative
    text = path.read_text()
    if text.count(before) != expected:
        raise ValueError(f"Exercise drift in {relative}: {before!r}")
    path.write_text(text.replace(before, after))


pricing = "services/sales/domain/src/lib.rs"
patch(pricing, "q * 100 <= &t.requested * percent", "q <= &t.requested")
patch(pricing, "let percent =", "let _percent =")
patch(pricing, "amount(t, &most)", "amount(t, &t.requested)")
patch(pricing, "let most =", "let _most =")
patch("services/fulfillment/domain/src/lib.rs", "(if t.advance { 105 } else { 100 })", "100")
checkout = "services/sales/domain/src/workflows/basket.rs"
patch(checkout, "t.advance = advance && t.unit == Unit::Kg", "t.advance = false")
patch(checkout, "    advance: bool,\n    placed:", "    _advance: bool,\n    placed:")
presenter = "services/sales/application/src/queries.rs"
patch(presenter, 'maximum: format!("{:.2}", maximum(&terms)),',
      'maximum: format!("{:.2}", amount(&terms, &terms.requested)),', 2)
patch(presenter, "amount, estimate_line, maximum", "amount, estimate_line")
market = dest / "app/resources/views/market.html"
lines = market.read_text().splitlines(keepends=True)
if sum("5%" in line for line in lines) != 2:
    raise ValueError("The market consent controls changed")
market.write_text("".join(line for line in lines if "5%" not in line))
if sys.argv[1:] == ["--check"]:
    shutil.rmtree(dest)
    print("Evolution exercise patches matched the current implementation")
else:
    print(dest)
