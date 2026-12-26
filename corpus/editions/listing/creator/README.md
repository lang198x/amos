# AMOS The Creator 1.1: our listing against its own

`lang198x-amos list` gives the same text as AMOS The Creator 1.1 for every line
of these two files.

| File | Lines | Identical | Marked as incomplete | Different |
| --- | ---: | ---: | ---: | ---: |
| [single.amos.txt](../pro/single.amos.txt) | 1,286 | 1,286 | 0 | 0 |
| [names.amos.txt](../names.amos.txt) | 13 | 13 | 0 | 0 |

Creator has fewer commands than AMOS Professional. It reads a name it does not
know as something else, such as a variable, so the first file also tests those.

We also compared the command tables. All 633 of Creator's commands are in
Professional's table, under the same code and name.

## What we did

1. Merged each file into a blank editor with **Merge Ascii**, so AMOS made the
   tokens.
2. Saved it with **Save As**, and separately with **Save Ascii**.
3. Listed the saved program with version 0.2.2, and compared it with AMOS's
   text, line by line and byte by byte.

The [observations](observations.json) hold the hashes, machine and firmware. The
saved programs stay private.

## What this does not show

- Other releases of this edition, or other extensions.
- That these files run. They are lists of commands, not programs.
- Locked or machine-code procedures, which neither file contains.
- Loading a saved program back into the editor, which we did not try here.
