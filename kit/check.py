"""Portable evidence checks for a project with an OKF bundle and pure Rust decisions."""

import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path


def require(cond, why):
    if not cond:
        raise SystemExit(why)


def digest(project):
    h = hashlib.sha256()
    roots = [
        "kit",
        project["kb_root"],
        project["contracts_root"],
        project["services_root"],
        project["tests_root"],
        *project.get("evidence_roots", []),
    ]
    files = [
        p
        for root in roots
        for p in Path(root).rglob("*")
        if p.is_file() and not p.is_symlink()
    ]
    files.extend(
        Path(f)
        for f in (
            "project.toml",
            "AGENTS.md",
            "README.md",
            "Cargo.toml",
            "Cargo.lock",
            "Makefile",
            "package.json",
            "package-lock.json",
            "compose.yaml",
        )
        if Path(f).exists()
    )
    generated = [Path(p) for p in project.get("generated_directories", [])]
    for f in sorted(files):
        if (
            "target" in f.parts
            or any(f.is_relative_to(folder) for folder in generated)
            or "__pycache__" in f.parts
            or f.name.startswith((".env", "bundle."))
        ):
            continue
        h.update(str(f).encode() + b"\0" + hashlib.sha256(f.read_bytes()).digest())
    return h.hexdigest()


def field(source, key):
    matches = re.findall(
        r"^" + re.escape(key) + r": (.+)$", source.split("---\n", 2)[1], re.MULTILINE
    )
    require(len(matches) == 1, "Expected one " + key)
    return json.loads(matches[0])


def dependencies(root):
    """Resolve aliases and local package names, including target-specific edges."""
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    for section in (manifest, *manifest.get("target", {}).values()):
        for group in ("dependencies", "build-dependencies"):
            for dep, options in section.get(group, {}).items():
                if not isinstance(options, dict):
                    yield dep, None
                elif "path" in options:
                    target = (root / options["path"]).resolve()
                    local = tomllib.loads((target / "Cargo.toml").read_text())
                    yield local["package"]["name"], target
                else:
                    yield options.get("package", dep), None


def check_effects(root, project):
    names = project["forbidden_domain_imports"]
    if names:
        forbidden = re.compile(r"\b(?:" + "|".join(map(re.escape, names)) + r")\b")
        for source in (root / "src").rglob("*.rs"):
            require(
                not forbidden.search(source.read_text()),
                "Forbidden effect " + str(source),
            )


def trace(config):
    project = config["project"]
    kb = Path(project["kb_root"])
    evidence = json.loads(Path(project["evidence_map"]).read_text())
    ids = {}
    for path in kb.rglob("*.md"):
        if path.name in ("log.md", "index.md"):
            continue
        source = path.read_text()
        code = field(source, "x-spec-id")
        require(
            re.fullmatch(r"[A-Z]{1,5}-[0-9]{3}", code) and code not in ids,
            "Invalid or duplicate ID " + code,
        )
        require(
            path.name.startswith(code.lower() + "-")
            and source.count("# " + code + " · ") == 1,
            "Noncanonical definition " + code,
        )
        require(
            len(re.findall(r"^# [A-Z]{1,5}-[0-9]{3} · ", source, re.MULTILINE)) == 1,
            "Multiple definitions " + code,
        )
        ids[code] = path
    require(
        evidence.keys() == ids.keys(),
        "Unmapped concept or missing definition "
        + str(sorted(ids.keys() ^ evidence.keys())),
    )
    table = {}
    reverse = {}
    for code, path in sorted(ids.items()):
        row = evidence[code]
        source = path.read_text()
        require(row["owner"] == field(source, "x-spec-owner"), "Owner mismatch " + code)
        links = re.findall(r"\[([A-Z]{1,5}-\d{3}) · [^\]]+\]\(([^)]+)\)", source)
        require(
            links and sorted(ref for ref, _ in links) == sorted(row["links"]),
            "Link mismatch " + code,
        )
        for ref, relative in links:
            require(
                ref in ids and ids[ref].resolve() == (path.parent / relative).resolve(),
                "Broken concept link " + ref,
            )
            require(code in evidence[ref]["links"], "One-way link " + code + " " + ref)
        files = row["evidence"]
        require(files and len(files) == len(set(files)), "Invalid evidence " + code)
        for file in files:
            p = Path(file)
            require(
                p.is_file()
                and p.resolve().is_relative_to(Path.cwd())
                and p.stat().st_size > 0,
                "Missing evidence " + file,
            )
            reverse.setdefault(file, []).append(code)
        if "examples" in row:
            cases = re.findall(
                r"^\| ([^|\n]+) \| ([^|\n]+) \|$",
                source.split("# Examples\n")[-1],
                re.MULTILINE,
            )[2:]
            require(
                cases and list(map(list, cases)) == row["examples"],
                "Example changed " + code,
            )
        if "verified:" in source.split("---\n", 2)[1]:
            approved = field(source, "x-spec-reviewed-sha256")
            content = source.replace('x-spec-reviewed-sha256: "' + approved + '"\n', "")
            require(
                hashlib.sha256(content.encode()).hexdigest() == approved,
                "Approval invalidated by edit " + code,
            )
        for anchor in row.get("symbols", []):
            file, symbol = anchor.split("#")
            require(
                file in files
                and re.search(
                    r"\bfn\s+" + re.escape(symbol) + r"\s*\(", Path(file).read_text()
                ),
                "Missing symbol " + anchor,
            )
            reverse.setdefault(anchor, []).append(code)
        for name in ([row["test"]] if "test" in row else []) + row.get("tests", []):
            pattern = (
                r"#\[(?:tokio::)?test\]\s*(?:async\s+)?fn\s+"
                + re.escape(name)
                + r"\s*\("
            )
            require(
                any(
                    re.search(pattern, Path(f).read_text())
                    for f in files
                    if f.endswith(".rs")
                ),
                "Missing test " + name,
            )
        if "type: Attested Computation\n" in source or "program" in row:
            require(
                "type: Attested Computation\n" in source
                and "runtime: python\n" in source
                and "program" in row,
                "Invalid computation " + code,
            )
            require(
                field(source, "parameters")
                == [{"name": "value", "type": "string", "required": True}],
                "Invalid binding " + code,
            )
            require(
                field(source, "executor")
                == {
                    "resource": "/references/execute.py",
                    "receipt": ["id", "value", "artifact", "result"],
                }
                and field(source, "attester") == {"resource": "/references/verify.py"},
                "Invalid verifier " + code,
            )
            require(
                field(source, "computation") == "/" + row["program"]
                and row["rule"] in row["links"]
                and evidence[row["rule"]].get("examples"),
                "Invalid program " + code,
            )
            program = kb / row["program"]
            require(
                program.is_file()
                and program.resolve().is_relative_to(kb.resolve())
                and hashlib.sha256(program.read_bytes()).hexdigest() == row["sha256"],
                "Changed computation " + code,
            )
        table[code] = {"document": str(path), **row}
    services = Path(project["services_root"])
    for shared, allowed in project.get("shared_dependencies", {}).items():
        root = services / shared
        for package, _ in dependencies(root):
            require(package in allowed, "Unexpected dependency " + package + " in " + shared)
        check_effects(root, project)
    for name in config["contexts"]:
        root = services / name
        for layer in ("application", "domain", "infra"):
            for package, target in dependencies(root / layer):
                if target is not None:
                    for other in config["contexts"]:
                        require(
                            other == name
                            or not target.is_relative_to(
                                (root.parent / other).resolve()
                            ),
                            "Cross-context dependency " + package,
                        )
                if layer == "application":
                    require(
                        package
                        in project["pure_dependencies"]
                        + project.get("application_dependencies", [])
                        + [name + "-domain", "ports", "anyhow"],
                        "Infrastructure in application " + name,
                    )
                if layer == "domain":
                    require(
                        package in project["pure_dependencies"],
                        "Impure manifest " + name,
                    )
                require(
                    all(
                        other == name or not package.startswith(other)
                        for other in config["contexts"]
                    ),
                    "Cross-context call " + name,
                )
            if layer == "domain":
                check_effects(root / layer, project)
    for path in (
        p
        for root in project.get("boundary_sources", [])
        for p in Path(root).rglob("*.rs")
    ):
        require(
            not re.search(r"\bsqlx\b|\.pool\(", path.read_text()),
            "Database handle outside infrastructure " + str(path),
        )
    Path("target").mkdir(exist_ok=True)
    for label, content in [("traceability", table), ("reverse", reverse)]:
        Path("target/" + label + ".json").write_text(
            json.dumps(content, indent=2, sort_keys=True) + "\n"
        )
    print(
        "Verified", len(table), "definitions and", len(reverse), "evidence references"
    )
    return table


def impact(table, query):
    hits = [
        k
        for k, row in table.items()
        if k == query
        or query == row["document"]
        or query in row["evidence"]
        or query in row.get("symbols", [])
    ]
    require(hits, "Unknown ID or path " + query)
    for code in hits:
        row = table[code]
        print(code, row["owner"], row["document"])
        for ref in row["links"]:
            print("  ", ref, table[ref]["document"])
        for file in row["evidence"] + row.get("symbols", []):
            print("  ", file)


def decisions(config, table, verify=None):
    project = config["project"]
    root = Path(project["kb_root"]) / "references"
    runner = project["decision_runner"]
    subprocess.run(["cargo", "build", "--quiet", "--locked", "-p", runner], check=True)
    binary = Path("target/debug") / runner
    binary_hash = hashlib.sha256(binary.read_bytes()).hexdigest()
    runs = []
    for code, row in table.items():
        if "program" not in row:
            continue
        for value, expected in table[row["rule"]]["examples"]:
            result = subprocess.check_output([binary, code, value], text=True).strip()
            require(
                result == expected,
                f"Domain mismatch {code} {value} expected {expected}, got {result}",
            )
            receipt = json.loads(
                subprocess.check_output(
                    [sys.executable, "-I", str(root / "execute.py"), code, value]
                )
            )
            require(
                receipt["id"] == code
                and receipt["value"] == value
                and receipt["result"] == expected,
                "Executor mismatch " + code,
            )
            verdict = subprocess.run(
                [sys.executable, "-I", str(root / "verify.py")],
                input=json.dumps(receipt),
                capture_output=True,
                check=False,
                text=True,
            )
            require(
                verdict.returncode == 0 and json.loads(verdict.stdout)["ok"] is True,
                "Attester rejected " + code,
            )
            runs.append(receipt)
    require(runs, "No computations ran")
    payload = {"runner_sha256": binary_hash, "runs": runs}
    if verify is not None:
        require(payload == verify, "Receipt differs from a fresh binding")
    print("Verified", len(runs), "reference calculations against domain decisions")
    return payload


def attest(config, table, verify=False):
    before = digest(config["project"])
    path = Path("target/receipts/local.json")
    old = json.loads(path.read_text()) if verify else None
    if verify:
        require(old.get("source_sha256") == before, "Receipt is stale")
    output = subprocess.check_output(
        ["cargo", "test", "--locked", "--workspace", "--", "--test-threads=1"],
        text=True,
    )
    names = sorted(
        {
            name
            for r in table.values()
            for name in (([r["test"]] if "test" in r else []) + r.get("tests", []))
        }
    )
    for name in names:
        require(
            re.search(
                r"(^|::|test )" + re.escape(name) + r" \.\.\. ok$", output, re.MULTILINE
            ),
            "Test did not run " + name,
        )
    computed = decisions(config, table, old["decisions"] if verify else None)
    require(before == digest(config["project"]), "Inputs changed while computing")
    receipt = {
        "source_sha256": before,
        "decisions": computed,
        "tests": names,
        "scope": "local working files",
        "human_verified": False,
    }
    if verify:
        require(receipt == old, "Unexpected receipt fields")
    else:
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_text(json.dumps(receipt, indent=2) + "\n")
    print("Verified" if verify else "Wrote", "deterministic receipt", before)


def extract(config):
    root = Path(__file__).parent
    words = config["project"]["reserved_words"]
    for f in root.rglob("*"):
        require(
            not f.is_symlink() or f.resolve().is_relative_to(root.resolve()),
            "External dependency " + str(f),
        )
        if f.is_file() and "target" not in f.parts and "__pycache__" not in f.parts:
            if f.name == "Cargo.toml":
                require(
                    not re.search(r"workspace\s*=\s*true", f.read_text()),
                    "Inherited manifest",
                )
                for dep in (
                    tomllib.loads(f.read_text()).get("dependencies", {}).values()
                ):
                    if isinstance(dep, dict) and "path" in dep:
                        require(
                            (f.parent / dep["path"])
                            .resolve()
                            .is_relative_to(root.resolve()),
                            "External package",
                        )
            require(
                not any(
                    re.search(
                        r"\b" + re.escape(w) + r"\b", f.read_text(), re.IGNORECASE
                    )
                    for w in words
                ),
                "Non-portable term in " + str(f),
            )
    with tempfile.TemporaryDirectory() as td:
        for skill in (root / "skills").iterdir():
            entry = skill / "SKILL.md"
            require(
                entry.is_file()
                and entry.read_text().startswith(
                    "---\nname: " + skill.name + "\ndescription: "
                ),
                "Invalid skill " + skill.name,
            )
            require(
                (Path(".agents/skills") / skill.name).resolve() == skill.resolve(),
                "Missing skill link " + skill.name,
            )
        copy = Path(td) / "kit"
        shutil.copytree(
            root, copy, ignore=shutil.ignore_patterns("target", "__pycache__")
        )
        subprocess.run(
            [
                "cargo",
                "test",
                "--offline",
                "--manifest-path",
                str(copy / "tools/Cargo.toml"),
                "--target-dir",
                str(Path("target/extracted").absolute()),
            ],
            cwd=td,
            check=True,
        )
        work = Path(td)
        project = config["project"]
        kb = Path(project["kb_root"])
        shutil.copytree(kb, work / kb)
        shutil.copy("project.toml", work)
        paths = {project["evidence_map"]}
        for row in json.loads(Path(project["evidence_map"]).read_text()).values():
            paths.update(row["evidence"])
        for name in config["contexts"]:
            folder = Path(project["services_root"]) / name
            paths.update(map(str, folder.rglob("Cargo.toml")))
        services = Path(project["services_root"])
        guarded = [services / name / "domain" for name in config["contexts"]]
        guarded.extend(services / name for name in project.get("shared_dependencies", {}))
        for crate in guarded:
            paths.update(map(str, (crate / "src").rglob("*.rs")))
        for path in services.rglob("Cargo.toml"):
            paths.add(str(path))
        for rel in paths:
            target = work / rel
            if not target.exists():
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(rel, target)
        subprocess.run([sys.executable, "kit/check.py", "trace"], cwd=td, check=True)
        key = next(iter(json.loads((work / project["evidence_map"]).read_text())))
        subprocess.run(
            [sys.executable, "kit/check.py", "impact", key],
            cwd=td,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        validate = [
            "cargo",
            "run",
            "--quiet",
            "--offline",
            "--manifest-path",
            str(copy / "tools/Cargo.toml"),
            "--target-dir",
            str(Path("target/extracted").absolute()),
            "--",
            str(kb),
        ]
        subprocess.run(validate, cwd=td, check=True)
        index = work / kb / "index.md"
        index.write_text(
            index.read_text() + "\n- [Missing](absent.md) - Broken link.\n"
        )
        broken = subprocess.run(
            validate, cwd=td, capture_output=True, check=False, text=True
        )
        require(
            broken.returncode and "absent.md" in broken.stderr,
            "Broken link was not diagnosed",
        )
    print(
        "Portable build, trace, impact and positive and negative bundle checks passed"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "command",
        choices=["trace", "attest", "verify", "decisions", "extract", "impact"],
    )
    parser.add_argument("query", nargs="?", default="")
    args = parser.parse_args()
    settings = tomllib.loads(Path("project.toml").read_text())
    if args.command == "extract":
        extract(settings)
    else:
        rows = trace(settings)
        if args.command in ("attest", "verify"):
            attest(settings, rows, args.command == "verify")
        if args.command == "impact":
            impact(rows, args.query)
        if args.command == "decisions":
            decisions(settings, rows)
