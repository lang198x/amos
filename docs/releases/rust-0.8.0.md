# Rust parser preview 0.8.0

Saved programs that use AMOS 3D, TOME or the AMOS Club extension can now be listed
and checked.

```sh
cargo install lang198x-amos --version 0.8.0 --locked
lang198x-amos list Example.AMOS
```

Of 620 private AMOS files that we tried, 584 are now supported in full, up from
565. The 19 others all used these extensions.

| Extension | Usual slot | Where the names are from |
| --- | --- | --- |
| AMOS 3D | 4 | Its publisher's released source |
| TOME | 7 | Its manual, *TOME Series IV* (1991), for the 21 commands that we have seen |
| AMOS Club | 9 | Its source, printed in AMOS Club Newsletter 5/6 |

- **A saved program gives only a slot number.** These are the slots that each
  extension was meant for. If a program had something else there, `list` can show the
  wrong names. The Club kept slot 9 for experiments, so it is the least certain.
- **A command that is not in these tables is still unknown**, and `check` says so.
- **The names are not used in plain text.** There, a word such as `Range` may be the
  program's own.

No types changed. It needs `format198x-commodore-amiga-amos` 0.1.7.

## Limits

Of the other 36 files, 13 are unsupported: 11 have procedures that are locked or are
machine code, and 2 have a loop that crosses an `If`. The rest are as in
[0.7.0](rust-0.7.0.md).
