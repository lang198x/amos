# Rust parser preview 0.2.1

`list` now shows double-precision numbers. A program that uses `Set Double
Precision` stores all its decimals that way, and 0.2.0 marked each one as missing.

```sh
cargo install lang198x-amos --version 0.2.1 --locked
lang198x-amos list Example.AMOS
```

The numbers appear as AMOS writes them, slips included: 1E20 is listed as
`1e+020.0`. We compared 55,376 numbers with AMOS Professional's own routine, and
all of them match.

We have also tried the listing in the real
[AMOS Professional 2.00 editor](https://github.com/lang198x/amos/blob/main/corpus/editions/listing/pro/README.md).
Every line of two files that it saved, 2,273 in all, matches its own text.
Listings from other editions are still unproven.

Everything else is as in
[0.2.0](https://github.com/lang198x/amos/blob/main/docs/releases/rust-0.2.0.md).
