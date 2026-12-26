# Design: text outside ASCII

**Status:** built, 2026-12-26, for version 0.7.0. [What we found](#what-we-found) is at
the end.

AMOS stores each character as one byte. We only give text for the plain ASCII ones,
so a single `ç` in a comment makes a whole program "unsupported". It should not.

## What real programs hold

We looked at our 620 private AMOS files with version 0.6.0. 86 have bytes outside
ASCII, and 77 of those have nothing else that we cannot read. So up to 565 files
could be supported in full, up from 488.

- **Every such byte is in a comment or a string.** None is in a name or a command.
  They are on 283 lines: 240 in comments and 43 in strings.
- **Most of the files have one letter.** 50 have `ç`, nearly always in the name of
  AMOS's author, François Lionet. 21 have `©`.
- **Bytes from `$A0` to `$FF` mostly read well as Latin-1**, the Amiga's own
  character set. In a few files they may be drawing characters instead.
- **Bytes below `$20`, and from `$7F` to `$9F`, are not letters in Latin-1.** Some
  programs use hundreds of them in strings.

## `check`: these bytes do not change the result

A string or a comment has the same meaning to the parser whatever it holds. So
`check` would no longer report these bytes there, and the program could pass. That
needs no guess about how a byte looks.

If one is ever in a name, or anywhere else, `check` would still say "unsupported".

## `list`: show Latin-1 letters

Bytes from `$A0` to `$FF` would be shown as Latin-1, so a listing says `François`
and not `Fran\xE7ois`. The others would still be shown as `\xNN`. `list` would still
exit with 2 when it shows any `\xNN`, because that text is not complete.

This changes the [read contract](read-contract.md), which says not to use Latin-1
without evidence. So we would first show the codes in all three editors, and
compare each character with Latin-1. If an edition shows something else for a code,
`list` would keep `\xNN` for it.

## What would change

- No change to the parser's public types, and no new dependencies.
- The output of `list` changes, so the version would be 0.7.0.
- A listing would hold more than ASCII. It is UTF-8, for today's editors and
  terminals. AMOS does not know UTF-8, so text that goes back to an Amiga would
  need to be turned into Latin-1 first.

## Order of work

1. Show the codes from `$7F` to `$FF` in all three editors, and record the results.
2. Change `check`, then `list`.
3. Run the private programs again, publish the counts, and release.

## Not included

Drawing characters from AMOS's own fonts, other countries' character sets, and
turning a listing back into a saved program.

## What we found

**All three editions show Latin-1 from `$A0` to `$FF`**, both in a running program and
in the editor. [The trials](../../corpus/editions/text/README.md) have the pictures.

`list` still shows two of those as `\xNN`, because a reader could miss them: `$A0`, a
space that is not an ordinary one, and `$AD`, a hyphen that today's software often
hides. Two private files have `$AD` in their comments.

The private programs, checked as `pro`:

| Result | Before | After |
| --- | ---: | ---: |
| Supported in full | 488 | 565 |
| Unsupported | 109 | 32 |
| Called invalid | 19 | 19 |
| Damaged or not a program | 4 | 4 |

The 32 have commands from extensions that we have no names for (19), procedures
that are locked or are machine code (11), or a loop that crosses an `If` (2).
