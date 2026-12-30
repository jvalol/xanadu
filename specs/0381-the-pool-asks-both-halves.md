# 0381 The pool asks both halves

**Status:** implemented
**Date:** 2026-12-29

Jake, after spec 0380 took the foot of the well from 35.7 ms to 22.5:
*it's better but there is still noticeable choppiness or frames
dropping.*

## What the measurement said

Four aims from the same spot at the foot of the well, with the readout
up:

| looking | work | draws | submitting | rest |
| --- | --- | --- | --- | --- |
| up the shaft | 23.5 ms | 590 | 11.7 | 9.2 |
| level | 23.4 ms | 578 | 11.6 | 9.3 |
| down | 12.8 ms | 216 | 1.2 | 9.1 |
| back | 12.9 ms | 318 | 1.3 | 9.1 |

Two costs, not one. The submitting swings with what is in the frustum
and the rest does not move at all: nine milliseconds a frame charged
wherever you stand and whatever you face.

A sampling profile of ten seconds of those frames named the nine. Of
6,080 samples on the main thread, 1,716 were in
`Renderer::update_water_mesh`, called from `Arcade::before_frame`,
rebuilding water meshes, recomputing their edges and building their
trees. The worker threads underneath were in `spa::Bubbles::on`,
`spa::foam_face`, `spa::caustic_face` and `spa::churning`.

## What is built

Spec 0308 says a surface nobody can see is not cut again, and that the
room and the frustum answer different questions, so a water wants both:
a cone goes through walls, and a wall is what makes the water behind it
unseeable. The tub takes both. The pool was left on the room alone, and
the pool is the largest sheet in the building.

It takes both now. `baths` and `tub` are worked out beside `outside`,
above the first water that wants them, rather than below.

| standing in | spec 0380 | now |
| --- | --- | --- |
| the well | 22.5 ms, rest 9.2 | 17.9 ms, rest 2.3 |
| the baths | 13.0 ms | 14.1 ms |
| the cellar | 4.9 ms | 5.5 ms |

Three interleaved rounds each. The baths does not move, and should not:
from in there you are looking at the pool, so it is cut. The cellar is
the control.

## Acceptance criteria

- The pool and the tub are each cut on the room and on the frustum, not
  on either alone. — `tests::the_water_in_the_baths_asks_both_halves`
- The water out of doors still asks whether you are out there. —
  `tests::the_water_in_the_field_asks_whether_you_are_out_there`
- Nothing writes a water surface without asking first. —
  `tests::every_surface_cut_every_frame_asks_whether_it_is_seen`

### Verified by hand

- The foot of the well, looking up: `--go well --cost`.

## Out of scope

**Eleven and a half milliseconds of submitting, for 590 draws.** That is
what is left and it is the frustum again, from the other side: at the
foot of a six metre shaft looking up at thirty degrees, the cone is out
in the cellar and the hall and the garden within a few metres, and every
one of those is behind a wall. Looking the other way it is 216 draws and
1.2 ms. The profile puts the cost at a third in `culling::pick`, a third
in the command encoder and a sixth in `write_buffer`'s memmove, with the
GPU itself at six tenths of a millisecond. Answering it means knowing
which rooms can see which, which nothing here does yet.

**The nine milliseconds still charged in the baths proper.** The pool is
in sight from in there, so it is cut, and that is right. Whether cutting
the largest sheet in the building has to cost seven milliseconds is a
different question from whether it should be cut at all.
