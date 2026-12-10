# 0245 — The sauna starts full

**Status:** implemented
**Date:** 2026-12-10

## Goal

Start the sauna as full of steam as its own door leaves it, rather than cold.

## Why there is anything to fix

Jake looked into the sauna twice on 2026-12-10, both times by flying straight
to a pose, and both times at a room four fifths empty. The second time, after
spec 0244 had put two and a half times as much steam in it: *this is not
thicker steam.*

It was. He had never seen it.

`steamy` starts at nought and walks toward one over `FILLS`, which is thirty
seconds. The door starts shut, so that whole thirty seconds is a room filling
with nobody watching, and a run that goes somewhere and takes a picture is
over in five. An offscreen pose run reaches 0.17 of full; his live runs were
twelve seconds in and reached 0.4. Both read as an empty sauna, because
`thick` is scaled by how full the room is as well as by how far down the fug
has reached, so four tenths full is nearer a sixth of the steam.

The deeper fault is the familiar one. The settled level was written out in two
places, the update's target and the field's initial value, and only one of
them was a settled room.

## Behavior

`spa::steamy(open)` answers how full a sauna with its door in that state ends
up: nought open, one shut. The update walks toward it and `load` starts there,
so there is one answer and both callers ask for it.

A building that has been standing has a full sauna. Opening the door still
empties it in `CLEARS`, and shutting it still fills it over `FILLS`, so the
thing you can watch happen is unchanged. What is gone is the thirty seconds of
it at the beginning that nobody asked for.

## Acceptance criteria

- a sauna whose door is shut is full of steam — `spa::tests::a_shut_sauna_is_full_of_steam`
- and it still fills from the ceiling down when it is not — `spa::tests::the_sauna_fills_from_the_ceiling_down`

## Out of scope

- The rest of the building's settling. Everything else in this room is
  already a pure function of the clock; the fug is integrated because
  filling has to be watchable, which is what made it the odd one out.
- `FILLS` and `CLEARS` themselves. Thirty seconds to fill is right for a
  room you shut yourself into; it was only wrong as an opening state.
