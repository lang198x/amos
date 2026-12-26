# Easy AMOS 1.01: our listing against its own

`lang198x-amos list` gives the same text as Easy AMOS 1.01, except for two
commands. Easy AMOS has its own names for them, and the listing shows AMOS
Professional's.

| Easy AMOS | Our listing |
| --- | --- |
| `Get Bob Palette` | `Get Sprite Palette` |
| `Tutor` | `\\\\\\\\\\\\\\\/` |

| File | Lines | Identical | Marked as incomplete | Different |
| --- | ---: | ---: | ---: | ---: |
| [single.amos.txt](../pro/single.amos.txt) | 1,286 | 1,285 | 0 | 1 |
| [names.amos.txt](../names.amos.txt) | 13 | 10 | 0 | 3 |

All four different lines use one of those commands. The listing does not mark
them, because each has a name in Professional's table. From version 0.3.0,
`list --edition easy` shows Easy AMOS's names, and all 1,299 lines match. Easy AMOS writes
`AMOS Basic V1.3` in the header, but we do not know that no other edition does,
so `list` does not go by it.

We also compared the command tables. All 658 of Easy AMOS's commands are in
Professional's table under the same code, and only those two names differ.

## What we did

1. Merged each file into a blank editor with **Merge Ascii**, so AMOS made the
   tokens.
2. Saved it with **Save As**, and separately with **Save Ascii**.
3. Listed the saved program with version 0.2.2, and compared it with AMOS's
   text, line by line and byte by byte.

The disk is not the copy in our [identity record](../../../opening/profiles/easy-1.01.json).
Of its 36 files, 35 are identical. The `EasyAMOS` program is the same size and
has the same version marker, but some of its bytes differ. We have not
established why.

The [observations](observations.json) hold the hashes, machine and firmware. The
saved programs stay private.

## What this does not show

- Other releases of this edition, or other extensions.
- That these files run. They are lists of commands, not programs.
- Locked or machine-code procedures, which neither file contains.
- Loading a saved program back into the editor, which we did not try here.
