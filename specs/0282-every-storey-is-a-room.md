# 0282: every storey is a room

**Status:** implemented
**Date:** 2026-12-12

## Goal

Climb the stair and stand in the room over the fire.

## Why there is anything to fix

Spec 0277 hollowed the ground floor of every building and filled
everything above it, so a cabin nine metres to the eaves was one room two
and a half metres high with six metres of solid cabin sitting on it. Spec
0280 furnished that room and 0281 cut its windows. From the street a house
had one floor you could see into and two rows of painted panes above it.

## What

Each storey is a room. The slab between two rooms is boards rather than a
ceiling under a floor, every room's windows are cut through, every room
has a lamp, and a stair runs from each floor to the one above it. The
rooms over the fire get a bed, a chest and a candle: a cabin's ground
floor is where the work is done and upstairs is where it is slept.

`village::storeys` already counted them. What was missing was that
anything was drawn to go with the count.

## The shell is one slab per boundary

`village::shell` laid a floor, filled the middle and capped it. It now
emits `rooms + 1` horizontal slabs, one for each boundary: earth at the
bottom, boards between each pair of rooms, a ceiling on top, and whatever
wall is left over between the top room and the eaves. The walls are
`wall_slabs_at(one, floor)`, cut by `village::openings` the way 0281 cut
the ground floor's.

## A step has to be boxed as a step

The first flight was boxed from each tread back to the flight's foot, a
closed string. Every tread then stood over the ones below it, so the only
surface on the whole flight was the top one and a body at the bottom was
walking at a wall eleven treads high. `cellar::steps` has boxed a step as
its own going since it was written; this does the same.

A going of 0.22 does not work either, whatever it is boxed as.
`walk::over_a_step` probes a radius and a half ahead and then carries the
body there, so on a going shorter than the probe the carry lands inside
the next riser and is refused: the step gains nothing and the body stays
where it was. The going is `cellar::TREAD`, which is 0.3, and there are
twelve rises to a storey.

## The flights turn and turn about

Stacked in one corner all the way up, the flight above is a ceiling over
the flight below: a body climbing out of the ground floor stopped six
treads up with its head against the second flight. Odd floors run their
flight against the other end wall. That also decides where the bed goes,
which is the middle of the hearth's wall: a room with a flight at one end
has the hole the flight below came up through at the other, and only the
middle is clear on every floor.

## The hole opens two treads early

`cabin::well_clears` finds the last tread a body can stand on with the
boards clear overhead, then opens the boards two treads before that and a
radius before those. The climb lifts the body a whole rise *where it
stands* and only then carries it forward, so the boards have to be open
over the tread it is leaving and not merely over the one it is going to.
And what is lifted is a sphere, which reaches a radius back down the
flight. Cut at the tread itself the lift is refused and the body walks at
the boards for the rest of the run.

## The room the stair did not fit

The cabin at `(-65.85, 0, -38.6)` was six by five and a half. A flight
stands 1.1 clear of the door's wall and is 3.3 long, so a room 4.9 deep
left half a metre of landing behind its head, and at 5.4 across the gap
between the table and the flight came out 0.95 against a body 0.9. The
building is seven by six and a half now. Space is free out here; the room
is grown rather than what is in it squeezed.

## Tests

- `cabin::tests::every_cabin_is_climbed_to_its_top_floor` drives a body up
  every flight of every cabin with the game's own `walk` and asks what
  floor it ended on. Controlled four ways: the flights stacked in one
  corner, no hole in the boards, the treads boxed back to the foot, and
  the going left short. Each fails, and each stops somewhere different.
- `cabin::tests::nothing_upstairs_stands_in_the_way_up` keeps the bed off
  the hole and off the landing. Controlled with the bed laid at the
  stair's own end.
- `village::tests::nothing_of_a_room_is_open_at_the_ceiling` runs over
  every floor now, and names `cabin::stairwell` as the one hole allowed.
  Without that it is a test nothing can satisfy once there is a way
  upstairs. Its original fault, the walls stopping at the ceiling's
  underside, still fails it.
- `cabin::tests::every_cabin_is_walked_from_its_door_to_the_fire` goes up
  the aisle between the table and the flight rather than straight at the
  hearth. Sent on the diagonal a body clips the table's corner and stops,
  which says nothing about whether the fire can be got to.
