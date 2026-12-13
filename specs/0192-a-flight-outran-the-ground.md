# 0192 A flight outran the ground

**Status:** implemented
**Date:** 2026-12-07

## Goal

Jake, in the same message as spec 0191's blue planet: *and then it ends up
somewhere i can't explain*. He flew his log again with `--where` on and
marked it. The track says where.

## Behaviour

What stops a flight out in the field is `field::patch_at`: the piece of
ground you are standing on, twelve metres across and three tenths of a metre
thick, carried under you and rebuilt every frame. That is right under a body
walking, and it is right for the reason `field::PATCH` gives, which is that a
tangent patch is only flat near where it touches.

A flight at `STRETCHES_MOST` crosses 13,440 metres a second, which is 224 in
a frame. Against a slab twelve across and a third of a metre thick, a dive
leaves it by the side or the bottom between one frame and the next and comes
out underneath.

His own track, half a second a line:

```
over    1143.3   room Hall     pitch -75.3
over      -1.0   room Cellar
over     -18.0   room Cellar
over     -35.0   room Cellar
```

**And under it there is no way back.** `field::underfoot_flat` answers false two
metres below the plan's own floor, which is how the building's cellar keeps
the field's grass off its ceiling. Once through the patch there is no ground
in the list at all, so the fall does not end: his track runs on to 596 metres
under the datum and was still going when he marked it. The room reads
`Cellar` thirty-six kilometres out in a field.

Driven from the line above, on his world and his seed, it reproduces exactly:
1,152 metres up to 10 under in half a second, then a fall that ends at 612
under.

### A clamp on the ball, not a bigger slab

The first build deepened the patch, off the pace's own constants, so that
nothing could cross it in a frame. It catches a dive that goes out of the
bottom and not one that goes out of the side, and at sixty degrees a dive did
the second: 1,197 metres under the datum and 1,501 under the grass. The patch
cannot be widened for the reason it is twelve metres.

So the flight is clamped to the ball instead. `Arcade::kept_over_the_ground`
takes where the flight left you and, if that is inside `world::radius() -
field::DROP + land::relief(up)`, puts you on it. The ball has no sides and no
thickness, so there is nothing to outrun, and the height is exactly the one
the ground is drawn at, read off `land::relief` so the two cannot come apart.

Only where the field is what holds you up, asked of where the frame started.
Indoors and in the cellar `field::underfoot` is false and this says nothing,
which is what keeps `--fly` able to go down the stairwell. God mode is a
different arm of the match in `aimed_and_moved` and does not come through
here at all.

Driven again with the clamp in, from his own position, the dive stops within
four centimetres of the grass at every pitch from thirty degrees to
eighty-nine.

## Acceptance criteria

- `tests::a_flight_cannot_end_under_the_drawn_ground`, which asks the rule
  three things: a flight that ended a kilometre inside the ball comes back
  on the grass, one that ended five hundred metres up is handed back
  untouched, and one asked from inside the hall is handed back untouched
  whatever it was. Take the clamp out and the first reports a flight left a
  thousand metres under the grass.
- `tests::a_flight_stops_at_the_ground_and_god_mode_does_not` is untouched
  and still passes, which is the claim that god mode still goes through.

## Out of scope

**A driven dive in the suite.** It was written first, Jake's own pitches off
his own log, and it could not be made to fail: the pace grows with the radius
and the fault needs both the pace and the relief, so on the arcade's own
world the patch still catches everything. A run has one radius, so what a
driven dive proves depends on which world the suite was given, and a test
whose control passes is a test that says nothing. The rule's own test has the
control instead.

**`field::underfoot` answering for the cellar thirty-six kilometres out.** That
is the half that turned a ten metre overshoot into an endless fall, and with
the clamp in nothing reaches it by flying. The guard is about the building's
own cellar and the honest fix is a footprint rather than a height, which is
a bigger change than this one.

**`stretches_to` reading the datum and not the drawn ground.** It decides how
fast you may go by `world::over_the_ground`, which out in the field is
hundreds of metres under the grass, so the pace is still wide open when you
are already level with the hilltops. Nothing here needs it, the clamp being
exact at any speed, but it is the reason a dive arrives as fast as it does.
