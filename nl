---
syntax: bash
tags: [ text ]
---
# Number every line, including empty ones:
nl -ba notes.txt

# Number nonempty lines starting at 10 and increment by 10:
nl -v 10 -i 10 notes.txt
