# 0281: the ground floor's windows are holes

**Status:** implemented
**Date:** 2026-12-12

## Goal

Stand in a cabin and see the street. Stand in the street and see the room.

## Why there is anything to fix

Spec 0280 put a room in each of the six cabins and the rooms were caves.
The one opening into a cabin was its door, so unless you were looking
straight at it the room was lit by its own fire against three metres of
flat render, and from the street a house was a facade with nothing behind
it.

Every window in the village was painted on: a surround and a pane drawn
proud of the wall, with the wall solid behind them. That was right while
nobody could get inside.

## What

The ground floor's windows are cut through the wall, the same way the door
has been since 0277. They wear a sill and a lintel in place of a surround
and a pane, and keep the shutters the painted ones have always had. The
storeys above are unchanged: they are still the filled block over the
ceiling, and a hole into a solid is a black rectangle.

## One cut for every opening

`cut_for_the_doorway` became `village::cut_for`, which takes a box, the way
its wall looks, and the openings. `village::openings` is the one list of
them: the door, then a window in every bay of every wall but the door's
own. Three things are cut by it, and they were three separate pieces of
reasoning before: the wall slabs, the stone course at the foot of a
rendered building, and the boards on the barn.

## The window starts where the stone stops

Taken as `WINDOW_UP - WINDOW_HIGH * 0.5` the opening's foot lands two and a
half centimetres below the stone course's top, so the cut took a notch out
of the stone and the sill then sat below the notch. A window sits on the
plinth: that is one fact, so it is written once, and the opening's low is
`STONE_UP`.

## What holds a window shut

Two things, and not either on its own. The opening is 0.85 across where a
body is 0.9, and its sill stands a metre up, which is over the walk's own
step. Taken down to the floor on its own the test still passed, because
nothing 0.85 wide lets a body by; widened on its own it still passed,
because the sill is too high to step onto. Broken together the body walks
out and keeps going: in the run that showed it, to fifty-three metres below
the village, because outside the walls there is nothing under it.

## Tests

- `village::tests::nothing_is_laid_across_an_opening`
- `village::tests::nobody_walks_out_through_a_window`
