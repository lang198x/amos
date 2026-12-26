# Design: commands from the edition's table

**Status:** built, 2026-12-26, for version 0.6.0. This was step 6 of the
[plan](analysis.md). [What we found](#what-we-found) is at the end.

The parser will read every ordinary AMOS command, such as `Ink` and `Screen Open`,
from the table that AMOS itself uses. It will also check how many values each one
takes, and whether each is a number or a string.

## Why this comes next

We checked our 620 private AMOS files with version 0.5.0, as `pro`. Of the 595 that
are unsupported, 484 use nothing else that we cannot read. So up to 488 files could
be supported in full, up from 4. Some may turn out to have wrong arguments instead.

What holds back the others:

| Cause | Files |
| --- | ---: |
| Text outside ASCII, such as accents | 86 |
| Extensions that we have no names for | 19 |
| Procedures that are hidden or machine code | 11 |
| A loop that crosses an `If` | 2 |

A file can have more than one cause.

## Most commands need no code of their own

`format198x-commodore-amiga-amos` already holds AMOS's table. For `Ink` it has three
entries, one for each form:

```text
Ink 2          I0
Ink 2,3        I0,0
Ink 2,3,4      I0,0,0
```

`I` is an instruction, and each `0` is a whole number. `2` is a string, and `t` is the
word `To`. The parser will read the values, then look for an entry that fits.

- **No entry has that many values:** invalid, as in AMOS.
- **A string where a number should be, or the other way round:** invalid. AMOS
  Professional says "Type mismatch". This is new, and applies to functions and
  procedure calls too.
- **A value left out**, as in `Screen Display 1,,40`: allowed where AMOS allows it.

## Some commands have rules of their own

About 25 do not follow the table, and keep a module each:

- **They change a variable:** `Inc`, `Dec`, `Add`, `Swap`, `Sort`, and `Mid$`, `Left$` or
  `Right$` before an equals sign.
- **They read input:** `Input` and `Line Input`, with a prompt or from a file.
- **They take a list of any length:** `Polyline`, `Polygon`, `Palette`, `Fade`, `Field`,
  `Call`, and the menu commands.
- **They have words inside:** `Channel ... To Sprite`, `Follow` and `Struc`.

## A rule to change

`AGENTS.md` says that each supported instruction has its own module. That would now
mean hundreds of files that say what the table says. The new rule is: **an
instruction has its own module only if the table does not describe it.**

## What the parser will give

A new `Command` view has the command's name and its values. `Cls` and `Wait Key`
follow the table, so they become commands too, and lose their own views. The
version will be 0.6.0. There are no new dependencies.

## Order of work

1. Try the unclear cases in all three editors: values left out, wrong types, and the
   commands with rules of their own.
2. Read commands from the table, and count their values.
3. Read the commands with rules of their own.
4. Check numbers and strings. Then release.

We will then run the private programs again. AMOS saved them, so we will look at
each kind of "invalid" before we trust it.

## Not included

Whether a value is in range, whether an array has been set up, jumps into a loop,
and text outside ASCII. The last holds back the most files after this step, so it
would come next.

## What we found

We tried 109 short programs in the editors. [The results](../../corpus/editions/commands/README.md)
give 325 answers, and the parser agrees with 306. It never calls something invalid
that an editor accepts. The others are things that it does not check: arrays with no
`Dim`, where `Set Buffer` and `Set Stack` can go, and `Add` with a third value but no
`To`, which AMOS misreads.

The private programs, checked as `pro`:

| Result | Before | After |
| --- | ---: | ---: |
| Supported in full | 4 | 488 |
| Unsupported | 595 | 109 |
| Called invalid | 17 | 19 |
| Damaged or not a program | 4 | 4 |

The two new invalid files share a line, `Vdialog$(1,0)=Array(...)`. `Array` gives a
number. AMOS Professional 2.00 refuses that line as well, so another release probably
saved them.

`Include` stays unsupported. It is in the table, but the other program can hold any
names, and `check` cannot see it.
