# 0419 A metre of the glitter is nearly clear

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake, on spec 0417: *we lost the sparkles that made it beautiful. In the
commit prior they were nearly perfect.*

## Behavior

0417 read the wash at the gantry as the eye being too near the patch and
faded the glitter by distance. The eye being near it is true and is not
the fault. The gantry is where you stand to *watch* a span go out, so
fading by distance puts the glitter out in the one place it was built to
be seen from.

The fault is that one density serves two readings. Standing at the
gantry, the glitter is between your eye and the timber an arm away as
much as it is between your eye and the far side of the patch. At 0.055
those came out the wrong way round: measured against the same frame with
no cloud in it, the near post moved 38 and the sparkle moved 25. The
wash was stronger than the thing it was washing.

A ray takes `1 - exp(-dense * metres)`, which saturates, so the two
readings come apart as the density falls. A fifth of it still takes most
of the light across a hundred and sixty metres of patch and takes almost
none across three metres of air.

| `PUFF_DENSE` | the near post | the sparkle |
| --- | --- | --- |
| 0.055 | 38 | 25 |
| 0.025 | 22 | 22 |
| 0.018 | 17 | 20 |
| **0.012** | **12** | **16** |
| 0.008 | 9 | 12 |

0.012: the wash down to a third, the glitter down to two thirds, and
past it the glitter starts going pale faster than the wash goes away.

## What else was tried

**Paling the colour toward white.** The cyan and violet stops of the
road's spectrum are what read worst against warm timber, so the colour
was pulled toward white at a half and at seven tenths. The scene stays
washed either way, in white rather than in cyan. The tint is the cloud
being in front of the wood, and what colour it is does not change that.

**Lifting the patch clear of the head.** The band's floor takes the
lower of the lead's height and the head's own, so it reaches down to
where you stand; taking the head out of that puts the whole patch
overhead. The timbers come out perfectly clean and the glitter goes out
of the frame with them.

Only the density separates the near reading from the far one, because
only the density is what makes them different.

## Acceptance criteria

- Three metres of the glitter take almost nothing, and the whole patch
  takes most of a ray. —
  `bridge::tests::a_metre_of_the_glitter_is_nearly_clear`

### Verified by hand

- `./stand "-476.04 264.25 15.94 265.78 -97.4 7.7 31.4" --spans 2
  --owed 4 --walking`, Enter, and watch a span out from under the jib.

## Out of scope

Whether 0.012 is the number. The table above is the measurement and the
band it sits in is wide; where in that band it belongs is Jake's eye and
not a test's.
