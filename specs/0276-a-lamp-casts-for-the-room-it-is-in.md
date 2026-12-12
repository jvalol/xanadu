# 0276: a lamp casts for the room it is in

**Status:** implemented
**Date:** 2026-12-12

## Goal

A lamp takes one of the engine's two shadow slots while the room it lights is
somewhere you could read a shadow in, and not from across the field.

## Why there is anything to fix

Jake made a clip and said the framerate was still choppy. Along the five
places he marked, from 85 to 200 metres out in the field, the frame's work
ran to 46 ms at the median and 65 at the ninety fifth percentile, against the
50 ms `blitzkit::MAX_DELTA_TIME` allows before the world starts running slow.

Both of the building's shadow casters already culled themselves, and both
asked only whether the lamp was in view. A frustum reaches as far as the
world does. So from two hundred metres out, a hearth burning in the hall was
in front of you, took a slot, and bought twelve cube faces over sixteen
million triangles of tree for a room that is a few pixels across.

This is spec 0275's pond arriving at the lamps, and the third place the same
mistake has been made: a thing is in view, so it must be worth drawing again.

## Behavior

One rule in one place, `worth_a_shadow`, which both casters ask: the lamp is
in the frustum **and** no further off than eight of its own reaches. That is
76 m for a hearth and 43 m for a gallery lamp, which is the room each one is
in and not much more.

A lamp that does not cast still lights. Nothing about the light depends on
the shadow, per engine spec 0022.

## Acceptance criteria

- a hearth casts from inside its hall, not from the field, and not from behind you — `tests::a_hearth_casts_for_its_hall_and_not_for_the_field`

### Verified by hand

The five poses Jake marked, three interleaved rounds of 300 frames each, as
the frame's own work in milliseconds:

| pose | as built | with the rule |
| --- | --- | --- |
| -186.75 (still) | 26.2 / 30.7 / 41.2 | 25.7 / 30.1 / 32.6 |
| -110.71 (turning) | 45.6 / 64.8 / 73.1 | 28.7 / 32.6 / 40.2 |
| -107.47 (turned) | 24.1 / 27.7 / 31.8 | 24.2 / 27.9 / 32.3 |
| -199.01 (strafing) | 30.6 / 68.9 / 86.3 | 29.8 / 66.6 / 78.6 |
| -201.43 (strafed) | 52.6 / 81.7 / 119.1 | 49.6 / 78.2 / 113.4 |

Median, ninety fifth percentile, worst. The frame's triangle count falls from
15.3 M to 11.1 M at the second pose and from 16.2 M to 14.0 M at the last.

**And it takes nothing away to look at.** At all five poses, every pixel
outside the cost plate is the same picture with the rule and without: 0 of
1,137,600 changed. That is also why eight reaches and not twelve: by 85
metres there is provably nothing left to keep.

## Out of scope

**The tail.** Two of the five poses still run to 66 and 78 ms at the ninety
fifth percentile against medians of 30 and 50. That is a spike roughly twice
a second and it survives this, spec 0275 and engine spec 0149. It has not
been found. Offscreen, nothing waits for a display, so some of a tail is the
CPU blocking on a full queue rather than work; the medians are the number to
trust until it is measured in a window.

**The field's detail.** `field::DETAILED` is 320 m, and 160 takes the last
pose's median from 49.5 ms to 29.7 with the same triangle count. That is a
change to what the field looks like, so it is Jake's.
