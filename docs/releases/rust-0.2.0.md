# Rust parser preview 0.2.0

You can now read a program saved by AMOS without AMOS itself. `lang198x-amos`
0.2.0 adds two commands that work on native `.AMOS` files:

```sh
cargo install lang198x-amos --version 0.2.0 --locked
lang198x-amos list Example.AMOS
lang198x-amos inspect Example.AMOS
```

`list` shows the program as text, as AMOS Professional's editor would. `inspect`
shows where the header, program and banks are. Neither changes the file.

## What to expect from a listing

We compared the listing code with AMOS Professional's own, run on an emulated
68000. Every line in which each command has a name gave the same text, except
nine that end in junk. The lines came from 616 different programs, which are not
published. Of those programs, 507 list completely.

- **An incomplete listing says so.** It marks each place with no text, says on
  standard error what is missing, and exits with 2.
- **Some extension commands have no name.** We have names for Music, Compact,
  Request, Compiler and IOPorts, in their usual slots.
- **Hidden procedures stay hidden.** The listing says where one is locked by its
  author, or stored as machine code.
- **Characters outside plain ASCII appear as `\xNN`.** Programs often use codes
  from AMOS's own fonts, so no standard encoding is right for them.
- **Older editions are unproven.** The names are AMOS Professional's. We have not
  yet compared a listing with text saved by Creator, Easy or any other edition.

| Exit | `list` | `inspect` |
| --- | --- | --- |
| 0 | Every part has text | The file was split |
| 1 | Damaged, or not an AMOS program | The same |
| 2 | Some part has no text | Not used |
| 64 | Usage or input error | The same |

## What has not changed

`check` and the library's `parse` and `check` are the same as in
[0.1.0](https://github.com/lang198x/amos/blob/main/docs/releases/rust-0.1.0.md),
with the same supported forms and limits. A listing can be complete and still use
forms that `check` does not support.

There is no native writer, bank reader, interpreter, compiler or language server.
The crate now has one dependency, `format198x-commodore-amiga-amos`, our own
reader for saved AMOS programs. It still requires Rust 1.98 or later.

The npm package stays at 0.3.0 and the VS Code preview at 0.3.1.
