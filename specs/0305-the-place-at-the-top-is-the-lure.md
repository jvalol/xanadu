# 0305 The place at the top is the lure

**Status:** implemented
**Date:** 2026-12-18

## Goal

Jake, 2026-12-18: *0054 is in the past, i think having something up in
the sky unreachable until the trail is completed is a lure.*

Asgard, its gold cloud and everything in them are drawn from the first
minute, whether or not a single question of the trail has been answered.
You still cannot get up there, and nothing up there holds you up.

## Behavior

**What changed is the argument, not the geometry.** Spec 0117 hid the
top because *a stone platform hanging in the air ahead of the deck would
be the end given away*, and spec 0056 said a hall in the sky with no way
up to it is worse than nothing. Both were written when the bridge was
the ending. The bridge is the promise now, visible and visibly unbuilt
from the first minute, and a promise wants something at the far end of
it: a way up to nothing is a worse offer than a way up to a place you
can already see.

**Drawn, and not reachable.** `valhalla::stops_you` and
`valhalla::solid_anchored` still answer nothing until the bridge is
whole, so the ball does not hold you and nothing up there can be
stood on or walked into. `valhalla::tests::nothing_until_the_bridge_is_there`
is unchanged and is what says so.

**The gate stays with the landing.** Spec 0058's riddle is asked of
somebody arriving, and spec 0117's landing is the thing arrived at, so
both wait for the last span. What is lifted is the place, the steading
on it, Asgard's wall and spec 0297's gold cloud.

**And the air is off up there.** Three kilometres from the field to the
ball, and the haze is full at 2.6: drawn the ordinary way the whole
steading came out as a pale blue-grey lump in the middle of its own
cloud, which is the fault `add_airless_mesh` exists for and which the
moon already uses. `heaven_ball`, Asgard's wall and a second cube,
`heaven_cube`, are uploaded airless, and `draw_valhalla` shadows the
cube it is handed with that one rather than deciding at each of thirty
pushes. Up close the haze over ten metres is nothing, so the same
meshes are right in both places.

**What it actually looks like from down there**, which is worth writing
down because it is not what the geometry suggests. The steading is on
top of the ball and the field is below it, so from the ground you see
the ball's underside, which takes no sun. In the evening that reads as a
dark body inside a glowing gold cloud. In a fair afternoon the cloud is
bright enough that the body nearly washes out: measured from the field
at a fair hour, the darkest pixel on the ball is 456 of 765 against a
sky of 483. The lure from the ground is the cloud. The place inside it
is what you come round to on the way up.

The grass tufts up there are still hazed, and are a third of a pixel at
that range.

## Acceptance criteria

- The gold cloud and what stands in it are drawn with nothing of the
  trail given. — `tests::asgard_is_up_there_with_nothing_given`
- And still nothing up there holds you up. —
  `valhalla::tests::nothing_until_the_bridge_is_there`

### Verified by hand

- It reads as a lure rather than as a smudge. — stand in the field and
  look up at it:
  `./stand --fly --pose 100,8,4.65,8,270,42,2890.0`

## Out of scope

Lighting the underside of the ball so the steading reads from below. The
sun is above it and the field is beneath it, and the dark side of a body
in the sky is the dark side of a body in the sky.

Any change to how the bridge grows. Spec 0117's deck is untouched: it is
still a sixth of the way out with nothing given and a span longer with
each question.

A way up that is not the bridge.
