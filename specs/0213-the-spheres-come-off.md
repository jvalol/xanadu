# 0213 — The spheres come off

**Status:** implemented
**Date:** 2026-12-09

## Goal

Take the 1,600 foam balls off the tub, leaving the painted crust as the
whole of the foam.

## Why there is anything to fix

Jake, 2026-12-09: *drop the spheres.*

They are what the foam used to be made of. Spec 0200 built it out of
3,600 balls, spec 0204 took that to 15,000, and spec 0205 built the crust
and cut them to 1,600 with a new job: not the foam, just the handful big
enough to stand off it and catch the light on their own.

Spec 0210 then gave the painted face lit domed bubbles about 2 cm across,
and the job went with it. What was left was 3 to 7.5 cm balls, lit by a
different rule from the surface they sat on, sitting on it as separate
objects. At rest about 620 to 740 of the 1,600 were alive at once, the
others dropped for having no crust under them or for being between lives.

They read as marbles, and worst where a ball lands at the crust's
shoreline: the check for crust under a ball was the same absolute 4 mm
for all of them, so a 7 cm ball could sit on 4 mm of foam with the rest
of it in open water.

## Behavior

Gone: `spa::BUBBLES`, `BUBBLE_THIN`, `BUBBLE_FAT`, `BUBBLE_LIVES`,
`SUNK`, `FOAM_GLOW`, `FOAM_VARIES`, `FOAM_IN`, `FOAM_OUT`,
`FOAM_SMALLEST`, `spa::foam_ball` and `spa::foam`, with the mesh, the
field on the game and the draw that used them.

`spa::tests::no_foam_hangs_over_the_tub` keeps its name and its claim and
loses the half of it that asked the balls. Spec 0212 had already given it
the crust, which is the only foam left to ask.

## Acceptance criteria

- no foam hangs over the side, which is now the crust alone — `spa::tests::no_foam_hangs_over_the_tub`

## Out of scope

- The water and the shell taking no light while the crust glows.
- Whether the crust alone is enough foam, which is Jake looking at it.
