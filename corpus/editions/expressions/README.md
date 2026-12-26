# How AMOS works out an expression

Easy AMOS 1.01, AMOS The Creator 1.1 and AMOS Professional 2.00 all give the
same answers, and they match the rules in the publisher's source. We chose
examples where the usual rules would give something else.

| Typed | How AMOS reads it | Printed | By the usual rules |
| --- | --- | ---: | ---: |
| `7*3/2` | `7*(3/2)` | 7 | 10 |
| `-2^2` | `(-2)^2` | 4 | -4 |
| `9 mod 4*2` | `9 mod (4*2)` | 1 | 2 |
| `0>1=0` | `(0>1)=0` | -1 | |
| `1 or 1 xor 1` | `(1 or 1) xor 1` | 0 | 1 |
| `Not A=1 and B=2` | `Not (A=1 and B=2)` | -1 | 0 |
| `5-Not 0+1` | `5-(Not (0+1))` | 7 | |
| `1 2+1` | `12+1` | 13 | |

`A` is 2 and `B` is 1. AMOS uses -1 for true.

Two results surprised us:

- **`(Not A=1)` is a syntax error.** `Not` takes everything that is left, and
  AMOS cannot then close the bracket.
- **`Wait  Key` with two spaces is not `Wait Key`.** AMOS reads `Wait`, and a
  variable called `KEY`. Easy AMOS and The Creator stop there, because `KEY` is 0.

| Edition | Editor | Results | `(Not A=1)` |
| --- | --- | --- | --- |
| Easy AMOS 1.01 | [editor](easy/editor.png) | [results](easy/results.png) | [error](easy/not-bracket.png) |
| The Creator 1.1 | [editor](creator/editor.png) | [results](creator/results.png) | [error](creator/not-bracket.png) |
| Professional 2.00 | [editor](pro/editor.png) | [results](pro/results.png) | [error](pro/not-bracket.png) |

We typed [examples.amos.txt](examples.amos.txt) into a blank editor and ran it
with F1. We tested [not-bracket.amos.txt](not-bracket.amos.txt) with F2. The first
three `Print` lines only move the results clear of the pointer. The
[observations](observations.json) hold the hashes, machines and firmware. The
Easy AMOS disk is the copy described in the [listing trial](../listing/easy/README.md).
