# Plan: check saved programs

**Status:** accepted, 2026-12-26. Steps 1 to 3 are done. Steps 4 to 6 each need a
design first.

`lang198x-amos check` will read a program saved by AMOS, list it, and run the
listing through the parser we already have. You will say which edition the
program is for: Easy AMOS, AMOS or AMOS Professional.

The connection is small. The parser is the real work, so most of this plan is
about the order in which it should grow.

## What happens today

On 2026-12-26 we listed 620 private AMOS files and ran `check` on each listing:

| Result | Files |
| --- | ---: |
| Supported in full | 3 |
| Unsupported | 595 |
| Called invalid, wrongly in every case we read | 18 |
| Damaged or not a program, so not checked | 4 |

There were about 127,700 reports in 184,681 lines. Most come from a few gaps:

- **Expressions, assignments, `If`, labels and procedure calls** cause about
  two-thirds. The parser knows only their simplest forms.
- **Commands** cause most of the rest. It knows four of the hundreds that AMOS has.
- **Strings in single quotes** cause the wrong "invalid" results we read. AMOS
  accepts `A$='"'`; our parser takes the quote for a misplaced comment.

We sorted the reports with a rough script, so treat the shares as a guide to
order, not as exact figures.

## Three editions

| Edition | `--edition` | Evidence so far |
| --- | --- | --- |
| Easy AMOS | `easy` | 658 commands in 1.01, two with their own names |
| AMOS | `amos` | 633 commands in The Creator 1.1 |
| AMOS Professional | `pro` | 778 table entries in 2.00 |

- **`list --edition easy`** shows Easy AMOS's own names, `Get Bob Palette` and
  `Tutor`. Without the option, `list` shows Professional's, as it does now.
- **`check` needs an edition**, and reports a command that the edition does not have.
- **We do not guess the edition.** AMOS Professional can save files for older
  editions, and we do not know which editions share a header.
- **Each edition means the release we tested.** Others, such as AMOS 1.3, need
  their own evidence.

The names belong in Format198x's reader, so its rule that one table serves every
edition will change with this work. Existing calls will keep working.

## What a report looks like

```text
Game.AMOS: line 12, column 5 (byte 1834): unsupported: ...
```

The line and column are in the listing, which is what AMOS shows. The byte is in
the saved file. For text that AMOS adds, such as a space, the byte is that of
the command it belongs to.

- **A part with no text means the result is incomplete.** `check` says so and
  exits with 2, even if the rest is fine. It never fills a gap with a guess.
- **Repeated reports are counted.** A long program can cause thousands, so
  `check` shows the first of each kind and how many there are.
- **A pass still means only that the parser knows every form.** It does not mean
  that the program runs.

## After steps 1 to 3

On 2026-12-26, for the seven files saved by the three editors, checking the saved
program gave the same reports, in the same places, as checking AMOS's own text.

The private programs, checked as `pro`:

| Result | Files |
| --- | ---: |
| Supported in full | 3 |
| Unsupported | 613 |
| Called invalid | 0 |
| Damaged or not a program | 4 |

Each program that says `AMOS Pro` in its header, apart from one, uses commands
that neither other edition has.

## Steps

Each step is its own pull request, and is useful without the next.

1. **Accept strings in single quotes.** This fixes the wrong "invalid" results.
2. **Separate the three editions** in Format198x's reader and in `list`.
3. **Let `check` read saved programs**, with the positions and counts above.
4. **Parse expressions**: arithmetic, comparisons, functions and arrays. Then
   use them in assignments, `Print` and `If`, including `Else` and nesting.
   [Built](expressions.md).
5. **Parse labels, procedures and loops.** [Built](structure.md).
6. **Parse commands from the edition's table**, with the number and kind of
   their arguments, instead of adding them one at a time. [Built](commands.md).
7. **Read text outside ASCII**, such as accents in comments and strings.
   [Built](text.md).
8. **Name the commands of AMOS 3D, TOME and AMOS Club.**
   [Built](#extensions-sold-separately).

Steps 4 to 6 change the parser's public types, so each needs a short design of
its own first.

## Extensions sold separately

After step 7, 19 of the private files were held back by commands from extensions in
slots 4, 7 and 9. [Release 0.8.0](../../docs/releases/rust-0.8.0.md) names them.

**A name can be checked by its size.** A command's code is its place in the
extension's table. Each entry there takes 4 bytes, the name, what it takes, and an
end mark, made up to an even number. So `Map View`, which takes `x,y To x,y`, needs 22
bytes, and the next code in use is 22 further on.

- **AMOS 3D:** all 31 codes in the files are in the table in its released source.
- **TOME:** the names in its manual fit all 21 codes. For 16, the space to the next
  command is exact. The other four, `Map Y`, `Map Brik`, `Paste Brik` and `Briks`, have
  unseen commands after them. `Map Check` is the last code, so nothing follows it to
  measure. A map editor calls it while it shows "Checking Map".
- **AMOS Club:** the files use one code, which is `Shuffle` in the printed source.

With the names, all 19 files passed `check`, which also compares the number and type
of the values at every use. That makes 584 supported in full, 13 unsupported, 19
called invalid, and 4 damaged or not a program.

## How we will know it works

- For the files saved by the three editors, our listing is the same as AMOS's own
  text, and both get the same reports. Since step 4, checking the saved program
  can give others, because it [keeps the words as they were saved](expressions.md#what-we-found).
- After each step we run all the private programs again, and publish the counts
  but not the programs. AMOS saved them, so any "invalid" result needs an
  explanation.
- Damaged files, unknown commands and hidden procedures never give a pass.

## Not included

Running or compiling programs, writing AMOS files, reading banks, and an editor
view.
