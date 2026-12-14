"""Read one receipt from standard input and independently bind and verify it."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

def verify(receipt):
    code, value = receipt["id"], receipt["value"]
    if not re.fullmatch(r"AC-[0-9]{3}", code) or not isinstance(value, str):
        return False
    root = Path(__file__).resolve().parents[1]
    (doc,) = (root / "computations").glob(code.lower() + "-*.md")
    body = doc.read_text()
    (relative,) = re.findall(r'^computation: "/([^"]+)"$', body, re.M)
    if relative != "references/" + code.lower() + ".py" or (root / relative).is_symlink():
        return False
    (name,) = re.findall(r"\]\(\.\./rules/([^/)]+\.md)\)", body)
    table = (root / "rules" / name).read_text().split("# Examples\n")[1]
    expected = dict(re.findall(r"^\| ([^|]+) \| ([^|]+) \|$", table, re.M)[2:])[value]
    source = (root / relative).read_bytes()
    digest = hashlib.sha256(source + b"\0" + value.encode()).hexdigest()
    if receipt != dict(id=code, value=value, result=expected, artifact=digest):
        return False
    output = subprocess.check_output([sys.executable, "-I", "-S", "-", value], input=source, timeout=5)
    return output.decode().strip() == expected

if __name__ == "__main__":
    try:
        ok = verify(json.load(sys.stdin))
    except (TypeError, ValueError, KeyError, OSError, IndexError, subprocess.SubprocessError):
        ok = False
    print(json.dumps({"ok": ok}))
    sys.exit(0 if ok else 1)
