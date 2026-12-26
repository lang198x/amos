# Rust parser preview 0.5.0

The parser now reads the statements that give an AMOS program its shape: loops,
jumps, labels, procedures and data. `check` also finds names that are missing.

```sh
cargo install lang198x-amos --version 0.5.0 --locked
lang198x-amos check --edition amos Example.AMOS
```

- **Loops** are `For`, `Repeat`, `While` and `Do`, with `Exit` and `Exit If`.
  `check` reports a loop with no end, a `Next` with the wrong variable, and an
  `Exit` with too few loops to leave.
- **Labels and jumps** include `Goto`, `Gosub`, `On`, `On Error`, `On Menu`, `Every`
  and `Resume`. A jump to a label that is not there is an error.
- **Procedures** are checked against their calls. `Prit` on its own is now an
  error, because there is no procedure called `Prit`.
- **Data and names** include `Data`, `Read`, `Restore`, `Dim`, `Shared`, `Global` and
  `Def Fn`.
- **Editions differ in three places**, and `check` says so. Only AMOS Professional
  accepts `On Break Proc`, a value after `Pop Proc`, or more after `End Proc`.

We [tried the rules](../../corpus/editions/structure/README.md) in Easy AMOS, AMOS and
AMOS Professional.

## Changes for programs that use the library

- `ast::Statement` has a variant for each new form. Calls and labels were
  unsupported before, and now have views with their names and arguments.
- A name on its own that no procedure has is `Invalid`. It was `Unsupported`.

There are no new dependencies.

## Limits

Most commands are still unsupported, such as `Ink` and `Screen Open`. Of 620 private
AMOS files that we tried, 4 are supported in full, up from 3. In 17 files `check`
finds an error: 16 use a procedure or label that they do not contain, and one has a
line with a missing operator.

`check` does not look at types, at whether an array has been set up, or at a jump
into the middle of a loop, which AMOS refuses. A loop that ends in a different `If`
from the one it starts in is unsupported, though AMOS can accept it. The
[plan](../../specifications/native-import/analysis.md) says what comes next.

Everything else is as in [0.4.0](rust-0.4.0.md).
