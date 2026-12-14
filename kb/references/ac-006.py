"""Bounded decimal text supplied as a quantity."""

import sys

value = sys.argv[1]
from decimal import Decimal
n = Decimal(value)
print(int(n) if 0 <= n <= 1000000 and n == n.to_integral_value() else "reject")
