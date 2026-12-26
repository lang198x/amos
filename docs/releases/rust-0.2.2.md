# Rust parser preview 0.2.2

`list` no longer puts a space in front of `Abs` and `Int`. Version 0.2.1 listed
`A=Abs(-3)` as `A= Abs(-3)`.

```sh
cargo install lang198x-amos --version 0.2.2 --locked
lang198x-amos list Example.AMOS
```

We found this by comparing the listing with text saved in three real editors:

- **[AMOS Professional 2.00](https://github.com/lang198x/amos/blob/main/corpus/editions/listing/pro/README.md)**: every line matches.
- **[AMOS The Creator 1.1](https://github.com/lang198x/amos/blob/main/corpus/editions/listing/creator/README.md)**: every line matches.
- **[Easy AMOS 1.01](https://github.com/lang198x/amos/blob/main/corpus/editions/listing/easy/README.md)**: every line matches, except where
  Easy AMOS has its own name for a command. `Get Bob Palette` is listed as
  `Get Sprite Palette`, and `Tutor` as a row of backslashes.

Everything else is as in
[0.2.1](https://github.com/lang198x/amos/blob/main/docs/releases/rust-0.2.1.md).
