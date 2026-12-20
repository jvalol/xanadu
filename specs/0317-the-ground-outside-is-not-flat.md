# 0317 The ground outside is not a flat plane at nought

**Status:** implemented
**Date:** 2026-12-19

## Goal

Stop the building deciding you are indoors because you are standing
below the height of its floor. The world is a globe and the field falls
away from the west wall, so the grass by the bridge's foot was answering
as a room underneath the hall.

## Why there is anything to fix

Jake, 2026-12-19, off his own clip: *grass near the onramp sounds like
wood.*

Off the same clip his feet were at `(-29.46, -0.21, 21.27)`, standing on
the field. `noise::room_at` opened with `at.y < -0.1`, meaning below the
hall's floor is below the building, and then picked which room from `z`
alone with no footprint on it. The baths are thirty-three metres deep
and eighty-four across and reach to x -95, well past the garden's west
face, so the grass around the runestone was inside their plan. He walked
tile in the open air. The two rooms' ceilings are at -3.60 and -0.30 and
he was above both.

`world::drops_over` puts the ground at the bridge's foot 0.21 down,
which is his log to the centimetre.

## Behavior

Before the branch about what is under the building, `room_at` asks
whether the point is out in the field at the height the field is
actually at: west of `field::starts`, and no further down than
`world::drops_over` at that distance, plus `STANDS_IN` for the tenth of
a metre the walk settles a body into a surface.

That is the one account of where the ground is, and it is asked of the
shell at that depth rather than of the whole half plane.

## Two bigger versions of this that are wrong

Both were written, measured and taken out. They are here because each
looks like the obvious fix.

**Giving up the whole half plane.** Letting the underground branch
decline everything west of `field::starts` is not a question about
sound. `plan::cut` asks `room_at` of every solid box's middle and throws
away what answers field, so the rock's courses came out of the
building's own footprint, `base::around` shrank with them, and a body
walking south off the grass stopped 0.83 under the rock's own floor. —
`base::tests::the_rock_is_walked_up_from_the_field`

**Taking the height out of `field::open`.** `open` is asked by the
sowing, by `padded` and by the sun's map, and all three mean a spot on
the field's own surface rather than the air or the rock. Without the
height, `padded` hands the pad's top to points under the baths' roof:
the same rock, the same 0.83, and twelve pictures behind it. A second
predicate was tried instead of a looser one, and `room::under`,
`cellar::room` and `field::outside` all existed for an afternoon before
the drop made them unnecessary. None of them are in the tree.

What both have in common is answering a question about a thin shell of
ground with a rule about a half plane. The drop is the thin shell.

## Acceptance criteria

- Every point over the baths' plan, from the bridge's foot to the
  field's own edge, from nought down to where the world puts the ground,
  is the field. —
  `noise::tests::the_ground_outside_is_not_the_room_under_it`
- Each room still sounds like what it is floored with. —
  `noise::tests::each_room_sounds_like_its_own_floor`
- A body walking in off the grass still gets up the rock. —
  `base::tests::the_rock_is_walked_up_from_the_field`

### Verified by hand

- Walk west off the garden and out to the runestone. The grass does not
  change underfoot. — `./stand --go stone`

## Out of scope

**What the field sounds like.** It is gravel, borrowed, and spec 0040
has said so since it was written. Jake in the same breath: *it should
sound like grass.* It should, and that wants a recording rather than a
predicate. This spec only stops the grass sounding like the room
underneath it.

**The landing at the top of the bridge**, which answers field and so
gets the same gravel. Valhalla's floor is its own question.

**`garden::under_the_sky`**, which reads a height against nought in the
same way. Nothing asking it today is out in the field, so nothing is
wrong, but it is the same assumption and the next thing to ask it from
out there will find it.
