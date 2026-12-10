# 0238 — Look at the paint

**Status:** implemented
**Date:** 2026-12-09

## Goal

A committed way to write the painted faces out as pictures, so what a
painter paints can be looked at rather than inferred from the frames it
ends up in.

## Why there is anything to fix

Four rounds of foam work read `foam_face` off the renders it appears in.
Two of those rounds guessed wrong about what it holds, and the guesses cost
a render each to disprove and were still wrong afterwards. Each round added
a scaffold test to dump the face and deleted it again, so the next round
started blind.

Jake, 2026-12-09: *dump the foam face and look at it.* One look settled
both guesses. `shade` is the lit colour of the bubble caps and falls to
near black between them; the alpha is the caps as discs and is clear
between them, so the dark is normally invisible. Lifting the alpha off a
floor is what made the dark show, and raising the floor above a band's cut
is what put a hard edge round every drift: the step was a band boundary and
not a rim.

## Behavior

`spa::faces::the_faces_as_pictures` writes `foam-lit.bmp`,
`foam-alpha.bmp` and `caustic-lit.bmp` to the folder named by `FACES_TO`,
and says so. Ignored, because it writes files and answers no question on
its own.

    FACES_TO=/tmp cargo test --release --bin xanadu the_faces -- --ignored --nocapture

`--nocapture` is not optional. The harness eats both of a test's streams
without it, so the line saying where the files went never arrives and a run
that wrote three files reads as having done nothing. Written down without
it first, and that is exactly how it came back.

A BMP rather than a PNG. `image` is a build dependency here, for shrinking
the cabinet screenshots, and is linked into neither the binary nor the
tests. A BMP is a 54 byte header and the rows backwards, so it costs a
dependency of nothing, and `sips` converts it.

`spa::face_at` is one account of a texel of the crust's paint, called by
both `foam_face` and the dumper. The first build of the dumper worked it
out a second time, which is a picture of the dumper rather than of the
paint the moment either changes.

## Acceptance criteria

The dumper writes files and is run by hand, so it has no test of its own.
What it guards is covered where the faces are: `spa::caustics` and the
foam's own tests.

## Out of scope

Making the crust read as a film in its calm parts, which is what the
looking was for. It needs the thin crust opaque and pale where it is now
lace, and the only handle on opacity is the band, so a floor under the
alpha steps at a band boundary wherever it is put. That is the same
staircase that killed per-band translucency in spec 0231. Lifting only the
colour avoids the step and moves 1% of the frame by more than 16 of 255,
because the thin bands cut their gaps away before colour can matter and
the thick ones are covered in standing bubbles.
