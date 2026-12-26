# Design: expressions, assignments, Print and If

**Status:** built, 2026-12-26, for version 0.4.0. This is step 4 of the
[plan](analysis.md), and [what we found](#what-we-found) is at the end.

The parser reads any AMOS expression, and uses it in assignments, `Print` and
`If`. Two things came first: a parser that splits words as AMOS does, and a move
to the syntax tree that our other languages use.

## AMOS's rules differ from most languages

These come from AMOS Professional's own evaluator, in the publisher's source
(`+ILib.s`, `New_Evalue`, and `+Verif.s`, `Ver_Evalue`), at the commit in
[sources.json](sources.json).

**Every operator has its own priority.** From the last to be worked out to the
first:

```text
xor  or  and  <>  ><  <=  =<  >=  =>  =  <  >  +  -  mod  *  /  ^
```

Most languages give `*` and `/` the same priority. AMOS does not, and with whole
numbers the answer can change:

| Expression | How AMOS reads it | Result | Many other languages |
| --- | --- | ---: | ---: |
| `7*3/2` | `7*(3/2)` | 7 | 10 |
| `-2^2` | `(-2)^2` | 4 | -4 |
| `Not A=1 and B=2`, with A=2 and B=1 | `Not (A=1 and B=2)` | -1 | 0 |

- **The same operator twice** is worked out from left to right.
- **A minus sign** belongs to the one value after it. Two in a row are an error.
- **`Not`** takes everything after it, up to a comma or the end of the
  expression. If it reaches a closing bracket, AMOS reports a syntax error.

**`If` has two forms.** With `Then`, it ends at the end of the line. Without, it
ends at `End If`, which can be on the same line: `If A=1 : B=2 : End If`. Real
programs use both, and `Else If`.

[All three editors](../../corpus/editions/expressions/README.md) give these results.

## Splitting words as AMOS does

AMOS's names can hold spaces: `X Mouse` and `Screen Open` are each one command. A
parser that splits at spaces cannot tell them from variables, so it needs AMOS's
table of commands.

- The Format198x reader already has the table. It will publish each edition's
  commands, with the kind and number of arguments each takes.
- The parser will match words against that table, using AMOS's own method.
- **We can prove this step.** A saved program holds the words as AMOS split them.
  We list each program, split the listing ourselves, and compare. Our 616
  readable programs hold about 185,000 lines.

A text listing uses AMOS Professional's table, as its only profile does now.

## Moving to the shared tree first

Our [first decision](../../decisions/first-language-kit.md) was to move AMOS to
`lang198x-syntax` when it gains a formatter. We will move now instead:

- Steps 4 to 6 write most of the parser. Writing it once is less work than
  writing it and then moving it.
- The public types change in this step anyway, and no published crate depends on
  `lang198x-amos`.
- It adds one dependency, which is ours and has none of its own.

The move changes no results. Every report on every private program must be the
same before and after it.

## What the parser will accept

- **Values:** whole numbers, `$FF`, `%1010`, decimals, and strings in either quote.
- **Names:** variables, array items, and functions with or without arguments. An
  argument can be left out where AMOS allows it, as in `At(,5)`.
- **Operators:** all of those above, with brackets.
- **Statements:** assignment to a name or array item; `Print` with `;` and `,`;
  and both forms of `If`, with `Else`, `Else If` and nesting.

It will not check types, whether an array exists, or the number of arguments.
Argument counts come with step 6.

## Order of work

Each is its own pull request:

1. Publish the command tables from the Format198x reader.
2. Move the parser to the shared tree, with no change in results.
3. Split words with the table, and compare with the saved programs.
4. Parse expressions, after running the examples in the three editors.
5. Use them in assignments, `Print` and `If`, then release.

We will give the new count of fully supported programs, whatever it is. It may
stay low, because most programs also use commands that wait for step 6.

## What we found

We built parts 3 to 5 in one pull request, because the parser cannot use the new
words without the new expressions.

**The words match.** Of 184,007 lines in the 616 private programs that we can
read, 183,968 split exactly as AMOS saved them. We left out 657 more that have a
part with no text. The other 39 lines all have a reason:

- A name that became a command in a later edition, or `Else` then `If`, which
  AMOS Professional reads as `Else If`.
- A carriage return inside a comment, on two lines.

A saved program records how it was split, so `check --edition` now uses that, and
these lines read correctly too.

So a saved program and its text can now give different reports. Of the seven files
saved by the three editors, six do. A text listing is always split with AMOS
Professional's commands, so `MULTI Wait` from The Creator, a variable and then
`Wait`, is read as Professional's `Multi Wait`.

**Every use of the new forms is read.** Checked as `pro`:

| Result | Files |
| --- | ---: |
| Supported in full | 3 |
| Unsupported | 612 |
| Called invalid | 1 |
| Damaged or not a program | 4 |

- The invalid file holds `If Y(N)64 Then Y(N)64`, which has no operator between
  `Y(N)` and `64`.
- What is left is for later steps: 90,813 uses of commands, 10,806 procedure
  calls and 7,237 labels.
- Still only 3 files are supported in full, because almost every program uses one
  of those.

**AMOS surprised us twice.** `(Not A)` is a syntax error, and a command's name
takes only one space where it has one.
