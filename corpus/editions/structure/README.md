# How AMOS checks loops, labels and procedures

Easy AMOS 1.01, AMOS The Creator 1.1 and AMOS Professional 2.00 follow the same
rules for loops, jumps, labels, procedures and data, with a few differences below.
We typed 54 short programs into the editors and tested each one with F2. Six of
them were only needed in the two earlier editions.

**A loop can cross an `If`.** All three accept this, because AMOS pairs loops
without looking at `If`:

```text
For I=1 To 3
If I=2
Next I
End If
```

| Rule | What AMOS says if a program breaks it |
| --- | --- |
| `Next` names the variable of its `For` | FOR without matching NEXT |
| `Exit` has enough loops to leave | Not enough loops to exit |
| `Exit` takes a plain number, not `1+1` | Syntax error |
| A label is in the same procedure as the jump | Undefined label |
| No jump goes into the middle of a loop | No jumps allowed into the middle of a loop |
| A procedure that is called is there | Undefined procedure |
| A call gives as many values as there are parameters | Illegal number of parameters |
| `Data` and `Def Fn` come first on their line | This instruction must be alone on a line |

`Goto 99` passes without a line 99, but `If 1 Then 99` does not. AMOS works out the
first when the program runs.

## Where the editions differ

| Program | Easy and The Creator | Professional |
| --- | --- | --- |
| `On Break Proc FOO` | Syntax error | No errors |
| `Pop Proc[2]` | Syntax error | No errors |
| `End Proc : Print 1` | Must be alone on a line | No errors |
| `If 1 Then Do`, with `Loop` on the next line | No errors | No jumps allowed into the middle of a loop |
| `Trap A=1` | Syntax error, as they have no `Trap` | No errors |

| Edition | Loop that crosses an `If` | `On Break Proc` |
| --- | --- | --- |
| Easy AMOS 1.01 | [accepted](easy/loop-crossing-if.png) | [refused](easy/on-break-proc.png) |
| The Creator 1.1 | [accepted](creator/loop-crossing-if.png) | [refused](creator/on-break-proc.png) |
| Professional 2.00 | [accepted](pro/loop-crossing-if.png) | [accepted](pro/on-break-proc.png) |

The [observations](observations.json) hold every program and result, with the
hashes, machines and firmware. We tested these programs but did not run them.
