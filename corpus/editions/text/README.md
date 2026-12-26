# Which characters AMOS shows

AMOS keeps each character as one byte. We compared what Easy AMOS 1.01, AMOS The
Creator 1.1 and AMOS Professional 2.00 show with Latin-1, the Amiga's own
character set.

**Every byte from `$A0` to `$FF` is its Latin-1 character, in all three.** A program
printed them in rows of 16, from `$40` up:

```basic
Curs Off
For J=4 To 15
Print J;
For I=0 To 15
Print Chr$(32);Chr$(J*16+I);
Next I
Print
Next J
Wait Key
```

Easy and The Creator draw the same characters. Professional has a font of its own.

- **`$7F` to `$9F` are drawing characters**, such as box corners, or nothing. Latin-1
  has no letters there.
- **`$AD` is a hyphen that AMOS shows.** Today's software often hides it.

**The editors show the same letters as a running program.** We held Alt and pressed
each letter key to type a string, then printed the code of each character. The
Professional editor took 21 characters, such as `å` for 229 and `ç` for 231. The two
earlier editors took three: `¾`, `¿` and `½`.

| Edition | Printed | Typed in the editor | Its codes |
| --- | --- | --- | --- |
| Easy AMOS 1.01 | [characters](easy/characters.png) | [editor](easy/editor.png) | [codes](easy/codes.png) |
| The Creator 1.1 | [characters](creator/characters.png) | [editor](creator/editor.png) | [codes](creator/codes.png) |
| Professional 2.00 | [characters](pro/characters.png) | [editor](pro/editor.png) | [codes](pro/codes.png) |

The [observations](observations.json) hold the programs and codes, with the hashes,
machines and firmware.
