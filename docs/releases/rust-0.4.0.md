# Rust parser preview 0.4.0

The parser now reads AMOS expressions, assignments, `Print` and both forms of
`If`, by AMOS's own rules.

```sh
cargo install lang198x-amos --version 0.4.0 --locked
lang198x-amos check --edition amos Example.AMOS
```

- **Expressions** can use every operator, function, array and bracket. AMOS gives
  each operator its own priority, so `7*3/2` is `7*(3/2)` and gives 7. [Easy AMOS,
  AMOS and AMOS Professional](../../corpus/editions/expressions/README.md) all agree.
- **`If`** works with `Then` or `End If`, with `Else`, `Else If` and nesting.
- **`Print`** takes any list of values, `Print #` and `Using`.
- **Words are split as AMOS splits them.** `PRINTER` is `Print` and a variable
  called `ER`. For a saved program, `check` uses the split that AMOS saved.

## Changes for programs that use the library

- `parse` takes an edition: `parse(source, Edition::AmosPro)`. `parse_saved` also
  takes the words of a saved program.
- `parse` and `check` give a [lossless syntax tree](https://github.com/lang198x/syntax),
  and `ast` has typed views of it. The old statement and expression types are gone.
- The crate now depends on `lang198x-syntax`.

## Limits

Labels, procedures, loops and most commands are still unsupported. Of 620 private
AMOS files that we tried, 3 are supported in full, as before, because almost every
program uses one of those. The parser does not check types or count arguments. A
pass means that it knows every form, not that the program runs. The
[plan](../../specifications/native-import/analysis.md) says what comes next.

Everything else is as in [0.3.0](rust-0.3.0.md).
