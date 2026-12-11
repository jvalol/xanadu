# 0265 — A roof behind the glass

**Status:** implemented
**Date:** 2026-12-11

## Goal

Flight is stopped by a ceiling in Elysium, the way it already is
everywhere else in the building. God mode still goes through.

## Why there is anything to fix

Jake, 2026-12-11, on a clip: *in fly mode i can go through ceilings which
should be impenetrable except in god mode.*

Spec 0138 drew that line and named the two modes for it. `--fly` is
stopped by what it meets and `--god` is not, on Jake's own wording at the
time: *fly should respect things like the ground or objects, but still
able to go up and around in space.*

The hole is one room. `Arcade::standing_on` answers what stops you, and
for Elysium it returns early with `elysium::solid` and nothing else, per
spec 0134: what stops you is what is on your layer. That list holds the
glass room's walls, through `glass::solid`, and never held its lid, which
is its own function because the arcade's side collides it through
`room::lids`.

Flown straight up from the middle of the floor for ten seconds, a body on
the arcade's layer rises 1.9 m and stops under the ceiling. On Elysium's
layer the same flight rises 168 metres and leaves the building.

## What was looked at and was sound

Every other room. Flown straight up for ten seconds from all seventeen
landmarks, the thirteen that are indoors rise between 0.25 and 2.89 m and
stop; the four that are not (the garden, the pond, the bridge, the
village, and Valhalla's hall) rise 168, which is open sky and is the
point of flying. Flown down onto the same seventeen from forty metres up,
every one lands on the roof rather than through it, so nothing tunnels
through a thin slab at a flyer's pace either.

The tesseract, which is the other early return in `standing_on`, has a
ceiling in `solid` and the flight stops 0.9 m under it.

The first fix tried was to add `room::lids` to `standing_on`, on the
reading that a lid is drawn and never collided. It changed nothing
measurable: every one of the ten lids already had its middle inside a box
that list held, because the building is stacked and a ceiling here is
usually the floor of the room above. It was taken out again rather than
shipped as a fix for a fault it did not touch.

## Behavior

`elysium::solid` pushes `glass::lid`, put through the same `placing` as
the walls, because this room is that room stood end for end.

## Acceptance criteria

- a flight straight up from this floor is stopped by this roof — `elysium::tests::you_cannot_fly_out_through_this_roof`
- a body put down anywhere in the building stays where it is put — `tests::you_can_stand_in_every_landmark`

## Out of scope

Flying at an angle into a corner, and anywhere a wall meets a lid. This
holds one flight, straight up from the middle of one floor, which is what
was broken and what was reported.

God mode, which is unchanged and still goes through everything by
`Going::godly`.
