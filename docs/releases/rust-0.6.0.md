# Rust parser preview 0.6.0

The parser now reads almost every AMOS command, such as `Ink` and `Screen Open`. It
also checks the values that each one takes.

```sh
cargo install lang198x-amos --version 0.6.0 --locked
lang198x-amos check --edition amos Example.AMOS
```

Of 620 private AMOS files that we tried, 488 are now supported in full, up from 4.

- **Commands come from AMOS's own table**, for the edition you choose. `check`
  reports a command with too many values, too few, or a `To` in the wrong place.
- **Numbers and strings are checked**, in commands, functions, assignments and
  procedure calls. `Ink "a"` and `A$=5` are errors, as they are in AMOS.
- **Commands with rules of their own** include `Input`, `Add`, `Swap`, `Sort`,
  `Palette`, `Fade`, `Polyline`, `Field`, `Channel` and the menu commands.
- **Editions differ in two more places**, and `check` follows them. Only AMOS
  Professional refuses a string as the condition of an `If`. Only The Creator
  refuses strings in `Min` and `Max`.

We [tried the rules](../../corpus/editions/commands/README.md) in Easy AMOS, AMOS and
AMOS Professional.

## Changes for programs that use the library

- `ast::Command` is the view for a command and its values. It replaces `ast::Cls`
  and `ast::WaitKey`, and `ast::Statement` has one variant for it.
- `kinds::COMMAND_STATEMENT` replaces `kinds::CLS` and `kinds::WAIT_KEY`.
- A value of the wrong type is `Invalid`. Before, it passed.

There are no new dependencies.

## Limits

Of the other 132 files, 109 are unsupported. Text outside ASCII, such as accents,
affects 86 of them, and others use extensions that we have no names for. In 19
files `check` finds an error: 16 use a procedure or label that they do not contain,
2 give a number to `Vdialog$`, which AMOS Professional 2.00 refuses too, and one has
a line with a missing operator. The last 4 are damaged, or are not programs.

`check` does not look at whether a value is in range, whether an array has been set
up, whether `Set Buffer` comes first, or at a jump into the middle of a loop.
`Include` is still unsupported, because `check` cannot see the other program.

Everything else is as in [0.5.0](rust-0.5.0.md).
