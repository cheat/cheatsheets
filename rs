---
syntax: bash
tags: [ text ]
---
# Transpose a whitespace-separated matrix with BSD rs:
rs -T < matrix.txt

# Reshape the input into rows of three fields:
rs 0 3 < matrix.txt
