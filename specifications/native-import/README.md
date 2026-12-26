# Read native AMOS files: proposed first step

Build a read-only importer that shows known source and preserves every unknown
byte. Start with a file inspector, then connect complete text projections to
the existing parser. Keep a native file's layout, readable text and language
analysis as three distinct results. None proves that a program will run.

The first two of the [four stages](qualification.md) are built, and the third has begun. The listing has
had its trials in [Professional 2.00](../../corpus/editions/listing/pro/README.md),
[Creator 1.1](../../corpus/editions/listing/creator/README.md) and
[Easy 1.01](../../corpus/editions/listing/easy/README.md). It matches the first two
in full, and Easy apart from two command names. Format198x's reader splits a file into its header, program
and banks, and lists the program. `lang198x-amos inspect` and `list` show the
results, and `check --edition` reads the listing with the parser. An editor view is still a proposal. This follows the
[three-edition trials](../../corpus/editions/perfect-ten/README.md), which test
typed text, and the earlier
[Easy Save/Load trial](../../corpus/editions/save-load/easy/README.md).

## The useful first result

A user supplies an existing native file. The inspector reports the header, body
and bank ranges. The lister shows readable text, and maps it back to the native
byte ranges. It labels unresolved regions. Neither overwrites the input.

We first proposed that the user choose a wire profile: the exact rules used to
read the bytes. On 2026-12-25 we replaced that with **one table for every
edition**, AMOS Professional's. It has every built-in code in the 616 different
programs we tried, from Creator 1.1 to Professional 2.00. The
[evidence](evidence.md#the-lister-and-real-programs) shows what that does and
does not prove.

The first source projections target the opening forms and Perfect 10 block.
We must qualify saved examples from Creator 1.1, Easy 1.01 and Pro 2.00 before
claiming this for each edition. Their shared typed-source results do not prove
shared tokens. Other revisions and extensions stay explicit, open work.

A complete projection may then enter the current source parser. An unsupported
parser form remains unsupported even when its native bytes were decoded well.
An incomplete projection cannot produce a clean whole-program analysis result.

## Ownership

| Owner | Proposed responsibility |
| --- | --- |
| Format198x | Native headers, lengths, record framing, wire-profile token maps, raw values, bank ranges and byte-linked listing segments. No AST or program execution. |
| Lang198x | Choose the wire and language profiles, convert text under an explicit encoding policy, compose source maps, then use the canonical parser and analysis. |
| Existing CLI | Read-only inspection first. Existing plain UTF-8 check behavior stays explicit. Native files do not silently enter the old text path. |
| Editor adapter | A later read-only view of projected text. No automatic `.AMOS` association, diagnostics or editing until the CLI path is qualified. |

Format198x's [BASIC tokeniser decision](https://github.com/format198x/format198x/blob/5cba1383852c44ebe18088e328da9ba7c7971752/decisions/basic-tokenisers.md)
places token bytes and listing at the format boundary. Lang198x keeps the typed
AST. We should use that precedent, with no shared AST or second parser.
These are responsibilities, not adopted Rust types or methods.

## Placement, decided on 2026-12-23

The reader starts in Format198x as `format198x-commodore-amiga-amos`, with
Lang198x as its first consumer. New formats may now start there without
graduating from another project. What follows is the case as it was put before
that decision.

The [Format198x instructions](https://github.com/format198x/format198x/blob/5cba1383852c44ebe18088e328da9ba7c7971752/AGENTS.md)
say: “A format crate is not started here.” The normal
graduation rule (the 198x family's decision *A format graduates out of the project that first needed it*, private)
moves an existing format implementation with its history and spec. We have no
AMOS implementation to move. Issue #4 also rules out a codec inside Lang198x.
We must settle this before creating one, rather than silently choosing a repo.

I recommend a narrow bootstrap exception: create the AMOS reader in Format198x,
with Lang198x as its named consumer and the original AMOS software as producer.
Record the exception in Format198x's decisions folder. Name the broader rule
it overrides and explain why no originating family implementation exists.
The proposed crate name is `format198x-commodore-amiga-amos`.

The alternative is to keep the design pending until an existing implementation
can meet the normal graduation route. Creating a private Lang198x codec would
conflict with the agreed boundary and is not proposed.

## Read the design

- [Evidence](evidence.md): headers, token records, source limits and open questions.
- [Read contract](read-contract.md): raw bytes, unknown forms, encoding and maps.
- [Qualification](qualification.md): fixtures, negative controls and staged delivery.
- [Placement decision](https://github.com/format198x/format198x/blob/main/decisions/commodore-amiga-amos.md): kept in Format198x, with the reader.
- [Source bindings](sources.json): pinned files and line-range hashes.

The next step is a parser that knows more of the language. The
[plan](analysis.md) gives the order. Native writing, compilation, execution, bank decoding,
include loading and an LSP remain outside this import milestone.
