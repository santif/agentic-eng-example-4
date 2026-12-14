"""Whole grams of grapes at $4.50 per kg plus one $2.00 avocado."""

import sys

value = sys.argv[1]
from decimal import Decimal, ROUND_HALF_UP
line = Decimal(value) * Decimal("4.50") / Decimal(1000)
print(Decimal("2.00") + line.quantize(Decimal("0.01"), rounding=ROUND_HALF_UP))
