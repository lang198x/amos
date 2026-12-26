# Rust parser preview 0.3.0

`check` now reads programs saved by AMOS, and you can choose between Easy AMOS,
AMOS and AMOS Professional.

```sh
cargo install lang198x-amos --version 0.3.0 --locked
lang198x-amos check --edition amos Example.AMOS
lang198x-amos list --edition easy Example.AMOS
```

- **`check --edition`** lists a saved program and reads it with the parser. Each
  report gives the line in the listing and the byte in the file. It also reports
  commands that the edition does not have.
- **`list --edition easy`** shows Easy AMOS's own names, `Get Bob Palette` and
  `Tutor`. Without an edition, `list` shows AMOS Professional's, as before.
- **Strings in single quotes** are accepted. `check` used to call `A$='"'` invalid.

The editions are `easy`, `amos` and `pro`, for Easy AMOS 1.01, AMOS The Creator
1.1 and AMOS Professional 2.00. A saved program does not say which it is for, so
`check` asks.

## Limits

The parser still knows only a [few forms](https://github.com/lang198x/amos/blob/main/docs/coverage.md).
Of 620 private AMOS files that we tried, it supports 3 in full. A pass means
that it knows every form, not that the program runs. The
[plan](https://github.com/lang198x/amos/blob/main/specifications/native-import/analysis.md)
says what comes next.

Everything else is as in
[0.2.2](https://github.com/lang198x/amos/blob/main/docs/releases/rust-0.2.2.md).
