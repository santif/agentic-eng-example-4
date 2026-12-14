"""Whole grams offered against 750 g without advance permission."""

import sys

value = sys.argv[1]
g = int(value)
print("reject" if g < 675 else "pack" if g <= 750 else "ask")
