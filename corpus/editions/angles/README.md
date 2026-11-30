# Angle default and Rnd's last value in Creator 1.1 and Professional 2.00

Both tested editions start in radians. `Degree` switches the trig functions to
degrees and `Radian` switches them back. Both also return the last random value
for `Rnd(0)` and print 0 for `Rnd(-1)`. The angle result matches both manuals.
The `Rnd(-1)` result matches the Professional manual but not the Creator
manual's description of a negative argument. These runs answer the open items
in [198x issue #173](https://github.com/stevehill1981/198x/issues/173).

## What each edition printed

[angles.amos.txt](angles.amos.txt) is the issue's probe, byte for byte:

| Row | Source line | Expected if radians are the default | Creator 1.1 | Professional 2.00 |
| --- | --- | --- | --- | --- |
| 1 | `Print Sin(90)` | about 0.894 | 0.893999 | 0.893999 |
| 2 | `Print Atan(1)` | about 0.785 | 0.7853981 | 0.7853981 |
| 3 | `Print Sin(90)` after `Degree` | 1 | 1 | 1 |
| 4 | `Print Atan(1)` after `Degree` | 45 | 45 | 45 |
| 5 | `Print Sin(90)` after `Radian` | about 0.894 | 0.893999 | 0.893999 |

[rnd-last.amos.txt](rnd-last.amos.txt) is a separate program, so the angle
result does not depend on it. It draws, asks for the last value with 0, draws
again, then asks with -1. A second draw sits between the two questions, so
`Rnd(0)` cannot change what `Rnd(-1)` should report.

| Row | Source line | Creator 1.1 | Professional 2.00 |
| --- | --- | --- | --- |
| 1 | `Print A` after `A=Rnd(1000)` | 297 | 406 |
| 2 | `Print Rnd(0)` | 297 | 406 |
| 3 | `Print B` after `B=Rnd(1000)` | 940 | 103 |
| 4 | `Print Rnd(-1)` | 0 | 0 |

The Creator manual says `Rnd` with a negative argument returns the last value it
produced ([extract](../../../specifications/editions/sources.json) line 6238).
Here `Rnd(-1)` printed 0, not 940. Instead, `Rnd(0)` returned the last value,
as the Professional manual describes (extract line 4339). This is one draw per
edition. It shows what these two installations did, not how every Creator
revision behaves or where the Creator wording came from.

Both manuals describe radians as the default (Creator line 6032, Professional
line 4193). Neither run contradicts them.

## How the trials ran

Each edition starts from its own cold boot in four 500-frame steps, with a copy
of the original disk image mounted before every restore. Creator's banner reads
**AMOS The Creator V 1.1**; Space (hold 3), then 150 frames, reaches the blank
editor. Professional's banner reads **AMOS Professional Version 2.00**; Return
(hold 3), then 30 frames, reaches the blank editor. That banner shows
registration details, so its capture is not published.

Each probe restores that edition's blank-editor snapshot and types the exact
source in 30-character pieces (hold 3, settle 30), saving a private checkpoint
between pieces. It then captures the listing, presses F1 (hold 3), runs 100
frames and captures the result. Every program stops at Wait Key; End is not
reached. Each emulator process has a 50-second limit, and every RPC response
is checked. RPC success alone was not taken as a result.

The first attempt typed 70-character pieces, as the
[Perfect 10 trials](../perfect-ten/README.md) did. Under heavy host load, three
of those processes hit the 50-second limit before finishing. Smaller pieces kept
each process inside the limit. Professional's angle probe completed both ways,
and both runs produced byte-identical result captures.

Creator's angle probe had printed nothing 100 frames after F1: the output
screen was open but empty ([capture](captures/creator/angles-after-100.png)).
Running on from the same checkpoint, all five rows were present at 300 frames
and unchanged at 1500. The 300-frame capture is the recorded result. The cause
of the delay is not diagnosed. Creator's Rnd probe and both Professional probes
had printed every row by 100 frames.

The pointer covers part of the first digit in rows 1 and 2 of each result
capture. The rest of each digit is legible, and row 5 of the angle probe repeats
row 1 in full. All 13 published captures were inspected.

## Bindings and limits

[cases.json](cases.json) binds the sources, captures, emulator, firmware, disks,
identity records and private blank-editor snapshots by hash. All calls use
Emu198x 0.46.2 (tag `v0.46.2`), as installed from the Homebrew tap. The Perfect
10 trials used 0.43.0; these runs do not reuse that evidence. Creator uses a PAL
A500+A501 with Kickstart 1.3, matching the
[Creator 1.1 profile](../../opening/profiles/creator-1.1.json). Professional
uses a PAL A1200 with Kickstart 3.1, matching the
[Professional 2.00 profile](../../opening/profiles/pro-2.00.json). Both disk
images hash the same before and after the runs.

These are typed-source trials, not native-file round trips. They do not
qualify Easy AMOS, other Creator or Professional revisions, the other trig
functions, or `Rnd` for any other argument. No parser semantics or highlighting
profiles change.

The probe sources are newly authored under the root software licence. Captures
record the original AMOS environment; they are evidence, not newly licensed
Lang198x software. No runtime disks, snapshots, registration details or private
media paths are included.
