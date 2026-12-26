# Design: labels, procedures and loops

**Status:** built, 2026-12-26, for version 0.5.0. This is step 5 of the
[plan](analysis.md). [What we found](#what-we-found) is at the end.

The parser will read the statements that give a program its shape: loops, jumps,
labels, procedures and data. It will also check that each loop is closed, and that
each label and procedure that a program names is there.

## Why this comes next

We checked our 620 private AMOS files with version 0.4.0. These statements are
63,368 of the 112,120 reports that are left. The most common are:

| Form | Uses |
| --- | ---: |
| Procedure calls | 10,806 |
| `Gosub` and `Return` | 8,396 |
| `Procedure` and `End Proc` | 8,338 |
| `For` and `Next` | 7,665 |
| Labels | 7,237 |
| `Data` | 6,496 |

Files supported in full would go from 3 to at most 15. The rest also use commands
that wait for step 6, such as `Ink` and `Screen Open`.

## AMOS's rules

These come from the check that AMOS Professional makes before it runs a program,
in the publisher's source (`+Verif.s`), at the commit in [sources.json](sources.json).

- **Loops** are `For`/`Next`, `Repeat`/`Until`, `While`/`Wend` and `Do`/`Loop`.
  `Next` can name its variable, which must then be the one in `For`.
- **`Exit`** leaves one loop, or as many as the number after it. `Exit If` takes a
  condition first. Asking for more loops than there are is an error.
- **A procedure** starts with a line of its own, and ends at the first line that
  begins with `End Proc`. It cannot hold another procedure.
- **Labels** are a name and a colon, or a number, at the start of a line. Each
  procedure has its own.
- **Jumps** can take a label or an expression: `Goto 100+X` is allowed.
- **`On`** takes a value, then `Goto`, `Gosub` or `Proc` and a list. `On Error`,
  `On Menu`, `Every` and `Resume` each have their own forms.
- **`Data`** takes expressions, not only plain values. It must come first on its
  line, or straight after a label.

**One rule needs a trial.** AMOS pairs loops without looking at `If`, so its source
seems to accept this:

```text
For I=1 To 3
If I=2
Next I
End If
```

We will run this and the other rules in all three editors before we rely on them.

## A name on its own becomes a procedure call

Today `check` calls `Prit` unsupported, because it could be a procedure. Once the
parser reads procedure calls, a misspelt command would look like one, and pass.

So `check` will look for the procedure in the same program, as AMOS does. If it is
not there, that is an error: `no procedure called Prit`. It will do the same for
labels, and count the arguments of each call.

Two cases cannot be checked:

- **A jump worked out while the program runs**, such as `Goto 100+X`, passes.
- **`Include`** adds lines from another file. A program that uses it stays
  unsupported, so a missing name is not called an error. None of our private
  programs do.

The parser will still not check types, or whether an array has been set up.

## What the parser will give

Each loop and procedure becomes a node that holds its body, as `If` does now. A
loop that is not closed keeps its text and gets one report, not one for every line
after it. `ast` gains a view for each form.

This adds to the public types. A program that matches on every kind of statement
must handle the new ones, so the version will be 0.5.0. There are no new
dependencies.

## Order of work

1. Run the rules above in the three editors.
2. Parse loops and `Exit`.
3. Parse labels, jumps, `On` and data.
4. Parse procedures, and check names and arguments. Then release.

After the release we will check the private programs again. AMOS can save a program
that it would refuse to run, so some may turn out to have missing names. We will
look at each kind before we call it invalid.

## What we found

We tried 54 short programs in the editors. [The results](../../corpus/editions/structure/README.md)
match the source, and settled three points:

- **A loop can cross an `If`.** AMOS accepts it, so `check` calls it unsupported, not
  invalid. A tree cannot hold two blocks that cross. Two private programs do it,
  with lines such as `If S=0 Then Loop`.
- **The editions differ.** Only Professional accepts `On Break Proc`, a value after
  `Pop Proc`, or more after `End Proc`. `check` reports these for the others.
- **AMOS refuses a jump into the middle of a loop.** `check` does not look for that.

The parser agrees with the editors on 142 of the 156 results. The rest are the loops
that cross an `If`, types, arrays without a `Dim`, jumps into a loop, and text after
`End Proc`. It calls nothing invalid that the editor accepts.

The private programs, checked as `pro`:

| Result | Before | After |
| --- | ---: | ---: |
| Supported in full | 3 | 4 |
| Unsupported | 612 | 595 |
| Called invalid | 1 | 17 |
| Damaged or not a program | 4 | 4 |

We looked for each missing name. In 15 programs, all calls to missing procedures go
to three names that the file does not contain. In one more, four labels are missing.
We had counted 11 of those files among the 15 that could be supported in full.
