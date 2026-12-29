# AMOS: what is done and what is open

The first AMOS milestones are complete. The parser reads almost every command in
AMOS The Creator 1.1, Easy AMOS 1.01 and AMOS Professional 2.00, from text or from a
saved `.AMOS` file.

| Milestone | Result | Issue |
| --- | --- | --- |
| Colouring | npm 0.3.0 and editor 0.3.1 are published. Code198x uses the npm package in its lessons. | [website #900](https://github.com/code198x/website/issues/900), closed |
| Parser | `lang198x-amos` 0.9.0 reads [these forms](coverage.md). `check` reports what is wrong, or not supported. | [#3](https://github.com/lang198x/amos/issues/3), closed |
| Saved programs | `list`, `inspect` and `check` read `.AMOS` files. Of 620 private files, 584 are supported in full. The [plan and results](../specifications/native-import/analysis.md) say how. | [#4](https://github.com/lang198x/amos/issues/4), closed |
| Editions | Each has its own commands, and `check --edition` uses them. The [comparison](../specifications/editions/README.md) covers the manuals, the command tables and trials in all three. | [#1](https://github.com/lang198x/amos/issues/1), closed |
| Bare `Cls` | It clears to the paper colour in all three. The Creator's manual says colour zero, and is wrong for 1.1. | [#2](https://github.com/lang198x/amos/issues/2), closed |
| Easy AMOS Save and Load | A saved program loads and runs in a fresh editor. | [#6](https://github.com/lang198x/amos/issues/6), closed |
| Editor support | [Lang198x LSP](https://github.com/lang198x/lsp) uses the parser for error reports, an outline and hover help. 0.9.0 adds what it needs for completion and signature help. | [lsp #13](https://github.com/lang198x/lsp/issues/13), [lsp #14](https://github.com/lang198x/lsp/issues/14) |

## Open

- **A loop that crosses an `If`** is unsupported. AMOS accepts it.
- **Procedures that are locked or stored as machine code** are not read.
- **Other releases are untested**, such as AMOS 1.3. The evidence is for the three
  versions named above.
- **Writing `.AMOS` files, reading banks, running and compiling programs** are not
  planned. Each would need its own design.

A successful check says that the parser knows the program's structure. It does not
show that the program runs. Property tests and fuzzing check that no source is lost;
they cannot replace trials in the original software.

Blitz, the next language, is now read by
[`lang198x-blitz`](https://github.com/lang198x/blitz).
