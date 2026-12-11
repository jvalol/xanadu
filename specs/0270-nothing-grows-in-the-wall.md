# 0270 — Nothing grows in the wall

**Status:** implemented

**Date:** 2026-12-11

## Goal

The field does not sow plants inside the wall it runs up against.

## Why there is anything to fix

Jake, 2026-12-11, with a picture taken standing beside it: *there are
some artifacts through the wall here.* A blade of grass and a fallen leaf
were standing out of a blank wall face, with nothing else near them.

`field::open` is `at.x < starts(reaches)`, and `starts` is the wall's east
face. The wall is 0.55 m thick and stands west of that line, so its own
thickness read as field. `field::bears`, which is the question the sowing
asks, is `open` and one more, so a tuft rolled anywhere in that 0.55 m was
planted in the middle of the stone and came out of both faces.

Nothing was wrong with the wall. `field::wall` builds it correctly and
`field::solid_turned` stops you at it. What grew there grew because the
field had not been told the wall was not field.

## Behavior

`bears` asks one more question: whether the spot is inside the wall's
thickness.

**The whole strip and not only the stretches `wall` builds.** Past the
garden's ends the field builds the wall; along the garden's own span the
garden's west wall stands in the same plane. The question is the same
question in both places, and asking it of one list and not the other is
the two-lists fault this building has fought a dozen times. In the gap it
leaves 0.55 m of bare ground across a doorway, which is what the floor of
a doorway is.

## Acceptance criteria

- nothing the field sows in the cells the wall runs through lands in the wall's thickness, and the sweep reads cells that really do grow things — `field::tests::nothing_is_sown_inside_the_wall`
- the field is still open everywhere clear of a room — `field::tests::nothing_of_the_field_is_over_a_room`

## Out of scope

What the wall looks like. Jake, in the same hour and about the same wall:
*the wall doesn't have an interior. i think it's meant to be the hotel but
i can't tell.* It is neither: it is the garden's west wall carried the
length of the field, and from the field side it is a blank slab four
metres tall with nothing on it. That it reads as nothing is a real
complaint and a separate one, and it is furnishing rather than
arithmetic.

Seeing through it from inside, which is back face culling and is what
every closed shape in this game does.
