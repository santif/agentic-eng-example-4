"""Milliseconds from opening until an approval."""

import sys

value = sys.argv[1]
print("Approved" if int(value) < 600000 else "Expired")
