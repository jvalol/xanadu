# 0291 A browser cuts a coarser street

**Status:** implemented
**Date:** 2026-12-14

## Goal

The page opens in about twenty seconds instead of about fifty.

Jake: *fix the load time, bake the street coarser in the browser.*

## What it actually costs, measured

On one thread, which is what a browser has:

| bake | seconds |
| --- | --- |
| `village::face` | 10.4 |
| `village::bumps` | 10.1 |
| `land::face` | 2.3 |
| every sky shell | 2.0 |
| `spa::foam_face` | 0.02 |
| `spa::caustic_face` | 0.00 |

So the street is twenty and a half seconds of it and the biggest single
item, and it is not most of the minute: the rest is the wasm module
compiling, the meshes and the uploads. An earlier account of this said the
street was most of the load and that was a guess rather than a reading.

## Behavior

**A quarter each way in a browser, which is a sixteenth of the texels.**
`COARSER_IN_A_BROWSER` is four, `face_wide` and `face_tall` are what the
bake actually uses, and `FACE_WIDE` and `FACE_TALL` stay the fine numbers
they always were. Twenty and a half seconds comes down to a little over
one, and the page went from fifty-odd to just under twenty, click to hall,
timed on a local copy of the built site.

**Keyed on the target and not on how many hands the machine has.** A
one-core machine would want this by the same arithmetic. Keyed there, the
street would be a different picture depending on which machine blessed the
gate's pictures, and the gate compares bytes. The reason this exists is a
page somebody is waiting in front of, which is a thing only a browser has.

**What is given up.** A browser's texel is 35.2 millimetres along the street
and 26.0 across, against a sett of 200 and a joint of 20. So a joint is
under a texel, which is the exact fault spec 0124 went up to 8192 to fix,
and the stones come out soft and rounded rather than cut.

They are still stones, and what carries them is not the picture. Spec 0144's
relief is cut fifty eight millimetres deep against a texel of thirty five,
so the depth of a sett resolves even where the width of its joint does not.
Three renders at full, half and a quarter were put in front of Jake rather
than argued about.

**Four and not eight.** At an eighth there are 2.8 texels to a sett along
the street, which is not a street of stones any more. That is the test's
control.

**`XANADU_COARSER=browser` cuts it here exactly as a browser cuts it**,
which is the only way to look at what a reader gets without opening the
page. Any other number is a number. Read once and kept, because the bake
asks this inside its own inner loop twelve million times a face.

## Acceptance criteria

- The coarseness divides the face evenly, saves a sixteenth of the texels, and leaves at least four texels to a sett each way. — `village::tests::a_browser_cuts_a_sixteenth_of_the_street_and_keeps_its_stones`

### Verified by hand

- The page opens in about twenty seconds. — `./build-web xanadu`, serve `blitzkit/site/public`, open `/arcadium/` and time the click. Done 2026-12-14.

## Out of scope

**The other twenty seconds**, which is the wasm compiling, the meshes and
the uploads, and is where the next of this would have to come from.

**The black screen itself.** The page puts "loading the building…" on the
button and then covers it with the canvas, so what a reader sees is twenty
seconds of nothing. Moving that message over the canvas until the first
frame would change the waiting more than shaving the wait would, and it is
a change to the site's own page rather than to this building.
