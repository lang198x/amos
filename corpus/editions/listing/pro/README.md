# AMOS Professional 2.00: our listing against its own

`lang198x-amos list` gives the same text as AMOS Professional 2.00 for every
line it can fully list in these two files. It marks the rest, and gets none
wrong without saying so.

| File | Lines | Identical | Marked as incomplete | Different |
| --- | ---: | ---: | ---: | ---: |
| [single.amos.txt](single.amos.txt) | 1,286 | 1,286 | 0 | 0 |
| [double.amos.txt](double.amos.txt) | 987 | 857 | 130 | 0 |

These are the results for version 0.2.0. All 130 marked lines hold a
double-precision number, because `Set Double Precision` in the second file makes
AMOS store every decimal that way. Version 0.2.1 lists those numbers, and gives
AMOS's text for all 987 lines.

## What we did

1. Wrote each file as text: command names from our table, then numbers, strings
   and short pieces of program.
2. Merged it into a blank editor with **Merge Ascii**, so AMOS made the tokens.
3. Saved it with **Save As**, and separately with **Save Ascii**.
4. Listed the saved program with `lang198x-amos` 0.2.0 from crates.io, and
   compared it with AMOS's text, line by line and byte by byte.
5. Loaded the first saved program into an editor that had not seen it. The
   [first screen](loaded.png) and the free-memory figure matched those from
   before the save. We did not compare the rest of the reloaded text.

The [observations](observations.json) hold the hashes, machine and firmware. The
saved programs stay private.

## What this does not show

- Other editions, or other extensions. Creator 1.1 and Easy 1.01 still need
  their own trials.
- That these files run. They are lists of commands, not programs.
- Locked or machine-code procedures, which neither file contains.
