# How AMOS checks commands and their values

Easy AMOS 1.01, AMOS The Creator 1.1 and AMOS Professional 2.00 check each command
against a table of the values it takes. We typed 109 short programs into the
editors and tested each one with F2. Two of them were only needed in the two
earlier editions.

| Rule | What AMOS says if a program breaks it |
| --- | --- |
| A command has a number of values that it can take | Syntax error |
| A number is not used as a string, or a string as a number | Type mismatch |
| Both sides of `+`, `-` and a comparison are of one type | Type mismatch |
| `Swap` takes two variables of one type | Type mismatch |
| `Match` takes an item of an array | Syntax error |

**A value can be left out beside a comma.** `Ink ,2`, `Ink 1,` and even `Print A+,1`
pass. It counts as a number, so `Load ,5` is a type mismatch. `Ink` with nothing
after it says "Type mismatch" too, not "Syntax error".

**Some odd forms pass.** `While A$` and `A$=-B$` are accepted by all three. So is
`Print Fn X("a")` when `X` takes a number.

## Where the editions differ

| Program | Easy | The Creator | Professional |
| --- | --- | --- | --- |
| `If A$ Then End` | No errors | No errors | Type mismatch |
| `Exit If A$` | No errors | No errors | Type mismatch |
| `A$=Max(B$,C$)` | No errors | Type mismatch | No errors |
| `Add A,1,2` | No errors | No errors | The editor stops with a software failure |

`Add` with a third value also needs `To` and a fourth. Without them, the published
source of AMOS skips the next word, whatever it is.

| Edition | `If A$ Then End` | `A$=Max(B$,C$)` |
| --- | --- | --- |
| Easy AMOS 1.01 | [accepted](easy/string-condition.png) | [accepted](easy/max-of-strings.png) |
| The Creator 1.1 | [accepted](creator/string-condition.png) | [refused](creator/max-of-strings.png) |
| Professional 2.00 | [refused](pro/string-condition.png) | [accepted](pro/max-of-strings.png) |

The [observations](observations.json) hold every program and result, with the
hashes, machines and firmware. We tested these programs but did not run them.
