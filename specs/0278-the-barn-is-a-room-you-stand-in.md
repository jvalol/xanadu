# 0278: the barn is a room you stand in

**Status:** implemented
**Date:** 2026-12-12

## Goal

The barn has something in it.

## Why there is anything to fix

Spec 0277 gave the village's seven buildings walls, floors, ceilings and
doors you can walk through, and left seven empty rooms. Jake's clip was
taken in the barn, which is the building he flew into, so the barn is the
first of them.

It is the one building of the seven with no storey over its ground floor,
so it is the only one whose inside is the whole building: 11.40 by 14.40
metres of floor under 5.65 of air.

## Behavior

`barn::built` finds it by [`village::Built::open_to_the_roof`] rather than
by its size or its place in the list.

Everything in `barn.rs` is placed in three numbers: how far out from the
wall the door is not in, how far along that wall, and how high. `barn::place`
turns those into a box in the village's own coordinates. **A frame and not
an axis**: the barn faces along x and the six cabins face along z, and the
barn has been turned before. Written against x and z, every number in the
file would be wrong the day somebody moved it, and wrong quietly.

What is in it:

- A hayloft, 4.6 metres deep at the end away from the door, with its floor
  at `village::STOREY` so the barn and the cabins read at the same scale.
  It is over your head and not a floor you reach: there is a ladder against
  its edge and no way up for a body.
- Two posts under its open edge, and eight bales, six stacked on the floor
  under it and two on the boards above.
- Three stalls down the wall the door is not in, with a feed trough behind
  them running the length of the run.
- Four tie beams across the room at 3.55, drawn into the walls at both ends
  rather than stopping a finger short of them.
- Two barrels inside the door and to one side of it. `cellar::BARREL` and
  the cellar's own `HOOPS`, because a cask in a barn and a cask in a cellar
  are the same object, and a cube hoop round a round barrel is a box with
  tabs on it.
- A lantern on a rod from the lowest beam.

The barn's floor is `aim::VILLAGE_EARTH` rather than the boards every other
building has, which is the one place the drawing asks
`Built::open_to_the_roof` for a reason other than geometry.

### The lantern is a fitting round a light that was already there

`village::lamps` has put a point light in every building at 0.45 of its
eaves since spec 0068, and in the barn that was a bright patch on a far
wall with nothing making it. The lantern is built round that point rather
than beside it, so there is no second account of where the barn's light is.

It is drawn with `push_fitting` and not with a colour past white. A colour
past one is still a multiplier on the light that reaches the face, and the
lamp is inside the lantern, so every face of it points away from the only
light in the room: painted `aim::GLASS_LAMP` it came out a flat blue-grey
box lit by the sky.

### A kerb stops at a wall

Walking into the barn turned up a course of `aim::VILLAGE_STONE` running
across its floor to the far wall. `village::kerbs` laid both kerbs the
whole length of the track, and the track's edge is exactly where the
buildings' fronts stand, so each kerb ran 0.15 metres inside the row of
buildings along it: through the barn, and through all six cabins.

It has been there since spec 0124 and nobody could get in to see it.

`village::clear_of_the_buildings` cuts each kerb where a building stands
on it. The street's staged shot moved by 485 pixels of 1,137,600, which is
0.04 per cent: what was taken away was never visible from the street.

## What holds it

- `barn::tests::the_barn_is_crossed_from_the_door_to_under_the_loft` walks
  a body of the game's own radius in at the door and across to the middle
  of the floor under the loft, and asks where it ended up rather than
  measuring the gaps. Control: `LOFT_UP` at 0.6 stops the body short.
- `barn::tests::a_stall_keeps_what_is_in_the_next_one` walks from one stall
  into the next and wants to be stopped. Control: the partitions out of
  `barn::solid` and the body walks through.
- `village::tests::no_kerb_is_laid_inside_a_building`. Control: the cut
  taken out, and it names the kerb and the building it crosses.

## What this is not

Six cabins are still empty rooms. The barn is one of seven.

The bales are boxes and read as crates. A bale is a bound thing with a
shape, and this one is a placeholder in the way the arcade's first pool
table rails were.

There is no way up to the loft. The ladder is drawn and a body cannot climb
it, since the arcade has no verb for a ladder and a rung is below the
walk's own step.
