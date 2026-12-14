"""Whole grams or the greatest charge under five percent permission."""

from decimal import Decimal, ROUND_HALF_UP
import sys

value = sys.argv[1]
if value == "maximum":
    grams = 750 * 105 // 100
    print((Decimal("4.50") * grams / 1000).quantize(Decimal(".01"), rounding=ROUND_HALF_UP))
else:
    grams = int(value)
    print("reject" if grams < 675 else "pack" if grams * 100 <= 750 * 105 else "ask")
