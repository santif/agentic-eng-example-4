"""Bind one approved example. Pass the computation ID and its literal input."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

def execute(code, value):
    if not re.fullmatch(r"AC-[0-9]{3}", code) or not isinstance(value, str):
        raise ValueError("Expected a computation identifier and a string")
    root = Path(__file__).resolve().parents[1]
    (doc,) = (root / "computations").glob(code.lower() + "-*.md")
    text = doc.read_text()
    (rule,) = re.findall(r"\]\(\.\./rules/([^/)]+\.md)\)", text)
    cases = (root / "rules" / rule).read_text().split("# Examples\n")[1]
    if value not in re.findall(r"^\| ([^|]+) \| [^|]+ \|$", cases, re.M)[2:]:
        raise ValueError("Unknown fixture parameter")
    filename = code.lower() + ".py"
    if f'computation: "/references/{filename}"' not in text.splitlines():
        raise ValueError("Incorrect computation binding")
    program = root / "references" / filename
    if program.is_symlink():
        raise ValueError("Invalid script path")
    source = program.read_bytes()
    artifact = hashlib.sha256(source + b"\0" + value.encode()).hexdigest()
    result = subprocess.check_output([sys.executable, "-I", "-S", "-", value], input=source, timeout=5)
    return dict(id=code, value=value, artifact=artifact, result=result.decode().strip())

if __name__ == "__main__":
    print(json.dumps(execute(*sys.argv[1:])))
