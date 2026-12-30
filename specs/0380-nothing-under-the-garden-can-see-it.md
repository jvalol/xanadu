# 0380 Nothing under the garden can see it

**Status:** implemented
**Date:** 2026-12-29

Jake, with a clip: *going up the well is extremely choppy.*

Measured before anything was touched, three interleaved rounds of five
warm seconds with the readout up:

| standing in | work | draws | triangles |
| --- | --- | --- | --- |
| the well | 35.7 ms | 1220 | 9.95 M |
| the baths | 18.7 ms | 527 | 4.65 M |
| the cellar | 4.9 ms | 290 | 2.10 M |

Twenty-eight frames a second at the foot of the well, in a stone shaft
six metres under the building, with the cellar one floor up at four and
nine tenths. The readout named *laying the cloud* and *cloud* in both
the well's frame and the baths', and in neither of them can you see any.

## What was wrong

`Room::can_see_outdoors` casts a ray from the eye at a grid of points in
the garden and answers yes if one of them is not blocked. The grid is
twenty-five points across the garden's footprint at each of three
heights, and the three heights were `0.3`, `eye.y`, and
`garden::HIGH`.

`eye.y` is a height in the garden only while the eye is in the garden.
From the baths it is six metres under the lawn, so the middle twenty-five
points were in the rock below the garden, where nothing is built to stop
a ray. Every place in the baths read as seeing the garden: the pool, the
hot tub, the sauna, the foot of the well and the room's own middle.

What that gate turns on is the sky, the air, the stars and the field, so
all of it was drawn from inside a sealed room.

## What is built

The middle height is `eye.y.clamp(0.0, garden::HIGH)`, which is what it
always meant: the garden's ground is nought and its walls stop at
`HIGH`. The eye's own height still decides the sample while the eye is
in that band, which is the case the grid was written for, a doorway
framing a patch that depends on where you stand.

Nothing else moved. Of the twenty-one landmarks, exactly the five in the
baths changed answer.

| standing in | work | draws | triangles |
| --- | --- | --- | --- |
| the well | 22.5 ms | 590 | 6.41 M |
| the baths | 13.0 ms | 236 | 2.02 M |
| the cellar | 4.9 ms | 290 | 2.10 M |

The cellar is the control and did not move.

## Acceptance criteria

- No landmark under the garden's ground, and not out of doors, reads as
  seeing the garden. —
  `room::tests::nothing_under_the_garden_can_see_it`
- A doorway that is not out of doors still sees out, so the gate is not
  shut rather than right. —
  `room::tests::the_field_is_in_sight_from_the_hall_doorway`,
  `room::tests::the_field_is_drawn_from_anywhere_it_can_be_seen`

### Verified by hand

- The well's frame no longer lays cloud. —
  `--go well --cost`.

## Out of scope

**The well is still 22.5 ms against the cellar's 4.9**, and that is a
second fault with a different cause: 590 draws of which ten and a half
milliseconds is submitting, against the cellar's 290 in one. Looking up
the shaft puts the cellar in the frustum through a shut door, and the
baths carries eight milliseconds of work the cellar does not. Neither
is this gate, and neither is measured yet.
