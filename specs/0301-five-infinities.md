# 0301 Five infinities

**Status:** implemented
**Date:** 2026-12-17

## Goal

Jake, 2026-12-17, of the trail that earns the bridge: *needs a better
story or something. i'm an author of code, not a screenwriter. but i'd
love ideas.* Shown three, he took this one.

The five stations were a list of things somebody had done: a book was a
handle and you pulled it, you got in the water, you solved a cube, you
found a way behind a wall, you walked in to a sun. Four of them are "you
found the way through" and one is a toy. Nothing in that list says why a
bridge to a hall among the stars is what it earns.

The building already has a better answer and has had it the whole time.
Its best rooms are each a different way of being endless, and that is the
only thing the arcade keeps coming back to:

- A picture with no bottom, on the gallery's back wall.
- A room inside itself, through the glass over the nook.
- A cube with a direction you cannot point at, behind the sixth display.
- Two mirrors facing each other, in the corridor off the nook.
- And the one that is only very large rather than endless, which is a
  solar system at the scale it really is.

So the trail is five infinities, and the bridge is what you get for
having met each of them. That is a reason to climb rather than a
checklist to clear, and it was written in the building before it was
written down.

## Behavior

**The five stations are those five rooms.** `trail::Asked` is
`DivedIntoTheSet`, `SteppedIntoTheTesseract`, `WalkedTheMirrors`,
`CrossedTheGlass`, `ReachedTheSun`, in that order, which is the order the
stone names them in and roughly the order they are easy in. Only the sun
is kept from the old five.

**Each is recorded by the room's own state and nothing is planted.** The
set asks `mandel::View::deep`, which is the number the panel's own
readout already shows; the tesseract asks whether you have been inside
it and are not now, the way out being the plinth you came in by; the
glass asks which layer you are on; the mirrors ask where your feet are,
through `mirrors::walked_it`; the sun asks whether you are in the room
behind the hall's end wall, through `behind::in_the_room`.

**The sun is the door and not the sun.** It asked `orrery::at_the_sun`
from 2026-11-21, eighty metres in through the model, which is the more
impressive place to arrive. The copy decided it the other way on
2026-12-23: Jake's line reads *find the invisible door in the arcade,
and the sun behind it*, and the door is the hard half of that. Somebody
who steps through, sees the sun across the room and turns round has done
what the line asks. The minimap still marks the sun itself, a marker
being where you are going rather than where the building is watching.

**Stepping in is not solving.** Jake took the tesseract off the trail on
2026-11-18, on the grounds that it is too complicated for a layperson and
that nothing that hard belongs between somebody and the end of the trail.
What is asked here is one press on a plinth, which is a door rather than
that room's puzzle: you are inside, the station is given, and whether you
ever work out where you are is your own business. The same reasoning
keeps the set at `mandel::DIVED` of a thousand, about eleven seconds of
holding a key, rather than at the bottom, which there is not one of.

**The cellar, the baths and the hall's secret are off the trail.** Those
rooms are unchanged and the bookcase still opens; nothing is recorded for
it. Getting behind the wall is still how you reach the sun, so the room
is on the way rather than on the list.

**Nothing is behind anything.** All five can be reached on a run that has
answered nothing, so the stone may name any of them first and the order
is taste rather than arithmetic. The old pairs, the case before the pool
and the wall before the sun, are gone with the stations.

## What the tests hold

- `trail::tests::nothing_is_asked_for_in_a_room_that_is_shut` replaces the
  ordering guard with the thing that would make the claim above false: no
  station stands in the cellar, the baths or the stair between them, which
  is the one part of the building behind a door nothing else in the trail
  opens.
- `tests::a_press_gives_its_room_up` presses the sixth display and gets
  nothing until it presses again and comes out, then gets the tesseract,
  once however long it stands either side of the door, and presses the
  cellar's case and gets nothing.

  **Coming out and not going in**, since 2026-12-23: the stone's line
  says you found your way back out, and it said it while you were still
  in there.
- `tests::a_room_reached_gives_itself_up` walks the mirrors, through the
  arcade's own sweep rather than a copy of its condition.
- `trail::tests::a_station_stands_where_its_own_room_would_record_it`
  holds the two markers a point on the floor can answer for, the sun and
  the far end of the mirrors.
- `tests::the_trail_walks_itself_to_heimdall` walks the whole of it: into
  the gallery, a dive, through the plinth and back out, down the mirrors,
  up the glass stair and through the ball both ways, out through the gap
  to the sun, and then the field and the bridge. A hundred and forty-seven
  seconds, where the old route took a hundred and twenty.

## What is left

The stone's lines are drafted and carry `[COPY - Jake]` until he reads
them. They are the only place the story is told to anybody, so they are
the part of this that is actually the writing.
