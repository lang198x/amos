# Rust parser preview 0.9.0

A Rust program can now ask which commands an edition has, what each one takes, and
which value a place in the text is in. This is for editors: it is what they need to
complete a command, or to show its values as someone types.

```sh
cargo add lang198x-amos@0.9.0
```

```rust
use lang198x_amos::{Edition, commands, value_at};

let all = commands(Edition::AmosPro);

let source = "Ink 1,Rnd(";
if let Some(found) = value_at(source, Edition::AmosPro, source.len()) {
    println!("value {} of {}", found.index() + 1, found.command().name());
}
```

- **`commands`** lists an edition's commands by name. For each, it says whether it
  can start a statement or give a value, and the type and separators of its values.
  AMOS Professional has 724, The Creator 625 and Easy AMOS 650.
- **`value_at`** finds the innermost command or function at a byte in the text, which
  value it is, and the signature that fits so far. The line can be half typed.

We compared `value_at` with the parser on 122,569 values in listings of 616 private
AMOS programs. It gave the same command and value for all but 29. Those are where a
listing uses a TOME name that plain text does not know, so its line is cut short.

Nothing that was public has changed. The command line works as it did.

## Limits

- **The values have no names.** AMOS's table gives only their types.
- **Some commands have rules that the table does not describe**, such as `Input` and
  `Palette`. They are marked `Usage::OwnRules`, and have no signatures.
- **Procedures are not included**, because they belong to the program and not to AMOS.
- **Extensions sold separately are not included.** In plain text, a word such as
  `Range` may be the program's own.

The rest are as in [0.8.0](rust-0.8.0.md).
