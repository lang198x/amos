# AMOS language kit

Parse small AMOS listings, check a bounded source surface, and
highlight AMOS, standalone AMAL and Interface source in Shiki and TextMate-based editors.

Highlighting follows the Professional manual, with opt-in AMOS 3D, standalone
AMAL and standalone Interface modes. Creator, Easy and other release/extension
revisions remain unqualified. The [readiness review](https://github.com/lang198x/amos/blob/main/docs/highlighting-readiness.md)
states the tested scope and remaining limits.

This is a bounded implementation. It builds an abstract syntax tree (AST),
which groups source into parts such as assignments and conditions. It keeps
every source token and its byte range. It can list the program in a native
`.AMOS` file as text. It does not write native files, compile programs or provide an LSP server. [Coverage](docs/coverage.md) names the
supported forms and result meanings; [provenance](docs/provenance.md) records
manual sources and original-runtime observations.

## Check a listing

The Rust parser preview is version **0.9.0**, separate from the highlighting
packages. With stable Rust 1.98 or later, install its CLI with
`cargo install lang198x-amos --version 0.9.0 --locked`, or add
`lang198x-amos = "0.9.0"` to your Rust dependencies. See the
[Rust preview notes](https://github.com/lang198x/amos/blob/main/docs/releases/rust-0.9.0.md)
for what is new, the supported syntax and the limits.

From a source checkout:

```sh
cargo run -- check --profile amos-pro-2.00-observed corpus/opening/sources/message.amos.txt
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

A successful result reports supported source structure. It does not establish
native runtime compatibility. Unsupported statements, unresolved statement calls and
unknown profiles cannot pass silently. The library exposes `parse` and `check`,
which give a [lossless syntax tree](https://github.com/lang198x/syntax) and typed
views of it. For editors, `commands` lists an edition's commands and the values that
each one takes, and `value_at` says which value a place in the text is in.
[Lang198x LSP](https://github.com/lang198x/lsp) is a language server that uses this
library. Each implemented instruction lives
in its own small Rust module under `src/instructions/`.

## Read a saved program

AMOS saves programs as tokens, not text. `list` shows one as text, `check` reads
it with the parser, and `inspect` shows the parts of the file:

```sh
lang198x-amos list Example.AMOS
```

```text
Print "Hello"
Wait Key
```

The text is what AMOS Professional's editor shows. To see another edition's, add
`--edition`:

| `--edition` | Release it stands for | Names that differ |
| --- | --- | --- |
| `easy` | [Easy AMOS 1.01](corpus/editions/listing/easy/README.md) | `Get Bob Palette` and `Tutor` |
| `amos` | [AMOS The Creator 1.1](corpus/editions/listing/creator/README.md) | none |
| `pro` | [AMOS Professional 2.00](corpus/editions/listing/pro/README.md) | none; this is the default |

We compared listings with text saved by each of the three. If a part has no text, the listing marks its place, standard
error says what is missing, and the command exits with 2. That happens with:

- commands from extensions other than Music, Compact, Request, Compiler, IOPorts,
  AMOS 3D, TOME and AMOS Club. A program gives only an extension's slot number, so
  the names are [those of the usual one](docs/releases/rust-0.8.0.md);
- procedures that are machine code, or that their author locked;
- characters shown as `\xNN`, such as AMOS's own drawing characters. Accented
  letters are shown as they are, because all three editions
  [use Latin-1](corpus/editions/text/README.md).

To check a saved program, say which edition it is for. The file does not say:

```sh
lang198x-amos check --edition amos Example.AMOS
```

```text
Example.AMOS: line 2, column 1 (byte 34): not in AMOS The Creator 1.1: Multi Wait (and 1 more)
```

The line and column are in the listing, and the byte is in the saved file. Each
kind of report appears once, where it first happens. The parser reads
[almost every AMOS command](docs/coverage.md), and fully supports 584 of the 620
private AMOS files that we tried. Any character can be in a string or a comment.

To see the parts:

```sh
lang198x-amos inspect Example.AMOS
```

```text
family: AMOS Basic (not the edition that saved it)
header: 0..16, "AMOS Basic V1.3 "
program: 20..24, 4 bytes, tokens not read
banks: 24..30, 6 bytes, not checked
```

Neither command changes the file. A file that is not an AMOS program, or that is
damaged or cut short, exits with 1.

## Highlight a listing

Highlighting preview **0.3.0 is published**; see the
[release notes](https://github.com/lang198x/amos/blob/main/docs/releases/0.3.0.md) for scope and limits. It adds standalone
AMAL/Interface and the readiness fixes.

The currently published dependency-free grammar package is available on npm
under the preview `next` tag (0.3.0). Install it in a consumer which already uses Shiki:

```sh
npm install @lang198x/amos@next
```

Use `@lang198x/amos@0.3.0` to pin this highlighting preview. A local tarball can also be
built with `npm pack --pack-destination dist` after creating `dist/`.

```js
import { createHighlighter } from 'shiki';
import amos from '@lang198x/amos';

const highlighter = await createHighlighter({
  langs: [amos],
  themes: ['dark-plus'],
});
const html = highlighter.codeToHtml('Print "Hello"', {
  lang: 'amos',
  theme: 'dark-plus',
});
highlighter.dispose();
```

For shiki-highlights' `shiki-highlight-api`:

```js
import { loadCustomLanguage, codeToHighlightHtml } from 'shiki-highlight-api';
import amos from '@lang198x/amos';

await loadCustomLanguage(amos);
const result = await codeToHighlightHtml('Print "Hello"', { lang: 'amos' });
```

Other TextMate consumers can use `syntaxes/amos.tmLanguage.json` directly.
The grammar provides theme-independent scopes; consumers choose their colours.
Compatibility with other engines must be tested before it is advertised.

## VS Code

Install [AMOS — Lang198x](https://marketplace.visualstudio.com/items?itemName=lang198x.lang198x-amos)
and select **Install Pre-Release Version** (0.3.1). The editor-only patch adds
public-listing metadata and installation text; its four grammars match npm
preview 0.3.0 exactly.

Alternatively, download the [0.3.1 VSIX](https://github.com/lang198x/amos/releases/download/v0.3.1/lang198x-lang198x-amos-0.3.1.vsix),
then use **Extensions: Install from VSIX**. Open a plain-text `.amos.txt` listing;
its mode should be **AMOS**. For another suffix, choose **Change Language Mode →
AMOS** explicitly. Native tokenised `.AMOS` files require decoding and are not
associated automatically. Select the optional 3D, AMAL and Interface modes
explicitly as described below.

The preview uses the active theme and colours the documented lexical subset.
It does not provide compiler errors, completion or a language server. Its
identifier is `lang198x.lang198x-amos`, with the approved L icon. Public preview
approval is recorded in the
[release decision](https://github.com/lang198x/amos/blob/main/decisions/marketplace-release-readiness.md).

`editors/vscode/` is a thin declarative extension. Its grammar is generated from
the canonical file; `npm run check:editor` fails on drift. Build an installable
VSIX with `python3 scripts/package-editor.py --pre-release --public`; this uses only Python's standard
library. The [game baseline](audit/2026-10-highlighting/README.md) identifies the
next highlighting groups without claiming full language coverage.

The 0.2.0 highlighting preview includes the
[full-game highlighting milestone](docs/coverage.md#full-game-highlighting-milestone).
Its pinned source and independently reviewed scope inventory check all 398
builtin/control-word and label occurrences in Bank or Risk in two themes.
Earlier preview assets retain their original grammar. The Rust parser has
its own releases, and includes the Perfect 10 block. See the
[0.2.0 release notes](https://github.com/lang198x/amos/blob/main/docs/releases/0.2.0.md) for that earlier milestone.

Preview 0.3.0 highlights 728 BASIC entries from the Professional manual.
The [core inventory](specifications/manual-core/README.md) maps each group to
its sources. The [coverage guide](docs/coverage.md) lists the forms and limits.
The older 0.2.0 preview keeps its 452-entry BASIC inventory.

AMOS 3D has a separate [59-record inventory](specifications/extensions/amos-3d/README.md).
Its opt-in mode has shipped since preview 0.2.0. AMAL and Interface are separate
text languages, included in preview 0.3.0. They do not inspect strings inside
BASIC. Choose the mode you need from the examples below.

We also keep source reviews for details that cannot be settled by highlighting:

- [Command index](https://github.com/lang198x/amos/blob/main/docs/command-index-review.md): all 818 Appendix G rows and known conflicts.
- [Manual appendices](https://github.com/lang198x/amos/blob/main/docs/manual-reconciliation.md): Music Extension sources and memory-bank layouts.
- [I/O boundaries](https://github.com/lang198x/amos/blob/main/docs/io-extension-boundary.md): serial/parallel forms and component identities.
- [Remaining gaps](https://github.com/lang198x/amos/blob/main/docs/highlighting-gaps.md): unresolved forms and edition checks.

These records do not qualify an installed edition or extension. A word can have
a colour even when its arguments are wrong or its command is not installed.

## Optional AMOS 3D highlighting

Preview 0.2.0 adds a separate `@lang198x/amos/amos-3d` registration. The default `amos`
registration and its file associations keep their existing behaviour.

For Shiki (and Astro's Shiki language configuration), register the opt-in profile:

```js
import amos3d from '@lang198x/amos/amos-3d';

const highlighter = await createHighlighter({
  langs: [amos3d],
  themes: ['dark-plus'],
});
const html = highlighter.codeToHtml('Td Redraw', {
  lang: 'amos-3d', theme: 'dark-plus',
});
```

Import `createHighlighter` from your existing Shiki installation. For Astro,
pass `[amos3d]` as `markdown.shikiConfig.langs` and use `amos-3d` code fences.
For shiki-highlight-api, pass `amos3d` to `loadCustomLanguage`. Other TextMate
consumers can use `@lang198x/amos/amos-3d.tmLanguage.json` directly.

In the 0.2.0 VS Code preview, choose **AMOS + AMOS 3D** from the language
mode selector. To remember it for a project, add a workspace association such as
`"files.associations": { "*.amos.txt": "amos-3d" }`. The profile selects vocabulary;
it does not install the extension, qualify a release or validate a program.

## Standalone AMAL highlighting

Current source adds `@lang198x/amos/amal`, the `amal` language registration and
`@lang198x/amos/amal.tmLanguage.json`. These are included in preview 0.3.0; published
0.2.0 does not export them. Load the registration with Shiki or
shiki-highlight-api in the same way as the AMOS modes, selecting `lang: 'amal'`:

```js
import amal from '@lang198x/amos/amal';

await highlighter.loadLanguage(amal);
const html = highlighter.codeToHtml('Target: Move 1,0,4; Pause; Jump Target', {
  lang: 'amal', theme: 'dark-plus',
});
```

For Astro, add `amal` to `markdown.shikiConfig.langs` and use `amal` code fences.
The source-built VS Code extension adds an explicit **AMAL** language mode.
Automatic file associations stay unchanged. This mode highlights standalone plain
text, not native animation banks or AMAL strings inside BASIC.

Capitalization carries meaning: `Anim`, `Animate` and `Anything` all reduce to
`A`, while `IF` is not the same significant-code sequence as `If`. Labels also
have one significant capital. The [AMAL scope and limits](specifications/amal/README.md)
describe register/instruction contexts and the neutral fallback for ambiguous
compact input. Colour does not establish syntax, label resolution or execution.

## Standalone Interface (preview 0.3.0)

Current source provides `@lang198x/amos/interface` and the explicit **AMOS
Interface** editor mode (`amos-interface`). Preview 0.3.0 includes
these; published 0.2.0 does not. Use the preview to try the mode:

```js
import { createHighlighter } from 'shiki';
import amosInterface from '@lang198x/amos/interface';

const highlighter = await createHighlighter({
  langs: [amosInterface],
  themes: ['dark-plus'],
});
const html = highlighter.codeToHtml("BAse 24,32; PRint 8,12,'Ready',3; EXit;", {
  lang: 'amos-interface', theme: 'dark-plus',
});
highlighter.dispose();
```

The mode recognises the 68 distinct codes behind 69 manual records, significant
capitals/lowercase padding, quotes, integer/binary/hex literals, P1–P9, operators
and punctuation. SW keeps a neutral builtin scope because it has two roles.
Min/Max and Call remain unresolved spellings; CAll/CA follows its definition.
No automatic association or BASIC-string injection is added. Colour does not
validate postfix expressions, terminators, custom names or native execution.
See the [Interface inventory and limits](https://github.com/lang198x/amos/blob/main/docs/interface-inventory.md).

## Verify source analysis

The parser reads [almost every AMOS command](docs/coverage.md) by AMOS's own rules,
which differ from most languages. We tried them in all three editions, for
[expressions](corpus/editions/expressions/README.md),
[loops, labels and procedures](corpus/editions/structure/README.md), and
[commands and their values](corpus/editions/commands/README.md).

See the [testing guide](https://github.com/lang198x/amos/blob/main/docs/testing.md) for fixture checks, generated property
tests and a bounded fuzz run. These checks test the host parser; native trials
remain separate evidence.

## Verify packages

Node 24 or later is required for package checks:

```sh
npm test
npm run check:editor
```

Integration tests require existing installations, not hidden downloads. Set
`AMOS_SHIKI_MODULE` to Shiki's module entry file and `AMOS_HIGHLIGHT_API_MODULE`
to shiki-highlight-api's ESM entry file, then run `npm run test:integrations`.
The integration preloader rejects incomplete Shiki tokenization before it can
count as verification evidence; a timeout remains a failed check. For a single
test file, retain `node --import ./tests/helpers/install-tokenization-guard.mjs --test tests/highlighting.test.mjs`.
Missing integrations fail the check; the suite never silently skips them.
See [verification](docs/verification.md) for versions actually exercised.

## Ownership and licence

Lang198x owns the AMOS frontend and highlighting. Format198x owns native file
codecs; Build198x owns media packaging. Native loadable output is a later
milestone, with direct compilation beyond the initial need.

New implementation and grammar: GPL-2.0-or-later, see LICENSE. Retained teaching
sources under `corpus/opening/`: MIT, see `corpus/LICENSE`. Runtime screenshots
are evidence of original software, not newly licensed Lang198x code.

## Preview publication

The npm preview uses GitHub Actions OIDC trusted publishing, bound to
`lang198x/amos` and `publish-preview.yml`. The successful 0.3.0 publication
verified the retained archive before publishing to next. Registry download bytes,
signature and provenance attestation are verified; latest remains 0.1.0.
See the [publishing procedure](https://github.com/lang198x/amos/blob/main/docs/releases/publishing.md) for future previews.
