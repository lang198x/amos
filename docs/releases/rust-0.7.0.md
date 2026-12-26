# Rust parser preview 0.7.0

An accent in a comment no longer makes a whole program "unsupported".

```sh
cargo install lang198x-amos --version 0.7.0 --locked
lang198x-amos check --edition amos Example.AMOS
```

Of 620 private AMOS files that we tried, 565 are now supported in full, up from
488. 77 files had nothing else that we could not read.

- **`check` accepts any character in a string or a comment**, because it does not
  change what the program means.
- **`list` shows the letters**, so you see `François` and not `Fran\xE7ois`. All three
  editions [show Latin-1](../../corpus/editions/text/README.md), the Amiga's own
  character set.

The listing is UTF-8, for today's software. To take one back to an Amiga, turn it
into Latin-1 first.

No types changed, and there are no new dependencies.

## Limits

`list` still shows a byte as `\xNN` if it is not a visible letter in Latin-1. That is
AMOS's drawing characters, control codes, and two that are easy to miss: a special
space (`\xA0`) and a hyphen that many programs hide (`\xAD`). The command then exits
with 2, because the text is not complete.

Of the other 55 files, 32 are unsupported: 19 use commands from extensions that we
have no names for, 11 have procedures that are locked or are machine code, and 2
have a loop that crosses an `If`. The rest are as in [0.6.0](rust-0.6.0.md).
