# 0277: the village buildings have insides

**Status:** implemented
**Date:** 2026-12-12

## Goal

Every one of the village's seven buildings is a room you walk into through
its own door.

## Why there is anything to fix

Jake made a clip and said the interior of these buildings needs a lot of
work. There was no interior. A building was one filled cube scaled to its
`walls()`, and `solid_flat` made that whole cube a collider, so on foot
nobody had ever been in one. He was flying, which is the only way in.

What he saw from inside was the world. A cube's inward faces are wound away
from you and drawn nowhere, so from the middle of the barn every wall is
absent and the pale bands across the view are the shingle courses, the
window frames and the stone footing seen edge on.

Two more faults were in there waiting, and both only became visible once the
doorway was a hole rather than a board painted on a wall.

**The barn's door hung in the air.** `doors()` took `one.long * 0.5` as the
distance from the middle to the front for all seven, and the barn is the one
building that faces along x. Its front face is at x = -105.85 and its door
sat at -104.35: a metre and a half clear of its own wall, since the village
was built.

**A door stood a hand's width from a window.** The door was 0.22 of the
front off the middle, which on the seven metre cabin is 1.54, and that
cabin's two bays put windows at 1.75 either side. 0.21 apart. On a painted
facade it read as untidy. With a hole cut at one of them it reads as a
mistake.

## Behavior

`village::shell` is a building's ground floor as the slabs it is built from:
a floor, a ceiling, the block of whatever storeys stand over it, and four
walls, with the doorway cut out of the one the building faces. `solid_flat`
takes the same slabs, so what stops you is what is drawn.

`village::Part` says which slab is which, because the collider does not care
and the drawing does. The floor is `aim::VILLAGE_TIMBER` and the ceiling is
that at 0.72; the walls keep the render they always had, so the street is
unchanged except where a door now is.

The door stands in a bay of its front, `village::door_bay`, and takes that
bay's ground floor window with it. `village::sideways` is the one frame the
door and the windows are both counted in; written twice, the two disagreed
in sign, which is how the door came to stand beside a window instead of
where a window was.

`village::cut_for_the_doorway` is the opening, and two things are cut by it.
The wall is the obvious one. The other is the stone course at its foot,
which stands a metre high against a 1.95 opening, so uncut it walled off the
bottom half of every door in the village.

`village::stone_courses` lays that course against the four walls rather than
filling the footprint. It was one block the size of the whole building, a
metre high, which outside is exactly the right picture and inside is a stone
plinth standing in the room at waist height. Nobody had been inside to see
it. It is buried half a wall deep, so it has a face outside and nothing at
all inside: a course taking the wall's full thickness puts its inner face in
the wall's own plane, and two drawn faces in one plane fight.

The door leaf stands open, flat against the inside of its own wall.

## What holds it

`village::tests::every_building_is_walked_into_through_its_door` drives a
body of the game's own radius with the game's own `walk`, for all seven
buildings: in at the door, through the opening, then across the room, and it
asks where the body ended up rather than measuring the gap.

It walks through first and crosses after, which is what a person does.
Aimed straight at the middle of the room from outside, the body goes
diagonally into the front wall and slides along it, and what the test then
reports is a doorway that does not open when the fault is that nobody aimed
at it.

Three controls, each run and each failing in the right way: pinching
`DOORWAY_WIDE` to 0.2 stops the body outside the front wall, taking the
other three walls out lets it walk out the back, and the second start, which
is at the back wall from outside, has to fail to get in and does.

## What this is not

It is not furniture. Seven rooms are plastered, floored and empty, and that
is the next piece of work rather than an oversight here.

The storeys over the ground floor are still a filled block. A cabin with
nine metres of eaves has three, and only the one you can reach is hollow.

The window openings are still painted on. A ground floor window you can see
into would want the same cut the door has.
