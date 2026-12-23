# Start the native AMOS reader in Format198x

**Status:** Approved on 2026-12-23. This record moves to Format198x's decisions
folder with the first code. A small implementation plan comes first.

The approval went further than the exception proposed below: any new format
may now start in Format198x, so this crate no longer needs one of its own. The
reasons and limits still stand.

## Proposed exception

Start `format198x-commodore-amiga-amos` directly in Format198x, with Lang198x as
its first named consumer. The original AMOS software produces the files.
There is no family implementation whose code and history can graduate.

For this crate only, override the Format198x instruction “A format crate is
not started here” and the normal bootstrap route in the
family graduation decision (the 198x family's decision *A format graduates out of the project that first needed it*, private).
The reason is narrow: our producer is outside the family, our consumer is known,
and the agreed Lang198x boundary forbids a private native codec. Building one
there just to move it would add work without changing who owns the contract.
This exception does not change how existing family format crates graduate.

## What it permits

After adoption and a small implementation plan, start with a read-only envelope
reader. Preserve native bytes and explicit wire profiles. Keep the existing
naming rule, stable Rust, no runtime dependencies, and the usual test/release
checks. New dependencies and public API choices still need their own agreement.

Move the canonical wire specification, source bindings and this adopted record
to Format198x with history. Lang198x keeps its source-analysis and editor
requirements and links to the moved wire specification. Keep one owner for each
rule; do not maintain two copies of the file format.

Native output, compilation, execution and broader language parsing are outside
this exception. Publication or a stable release also requires separate review.

## Reconsult before

Starting another format directly in Format198x, adding native output, changing
the ownership split, or copying these format rules back into Lang198x.
