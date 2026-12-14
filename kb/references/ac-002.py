"""Unpaused idle milliseconds on an assigned open task."""

import sys

value = sys.argv[1]
print("eligible" if int(value) >= 900000 else "denied")
