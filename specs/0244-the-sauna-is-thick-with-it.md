# 0244 — The sauna is thick with it

**Status:** implemented
**Date:** 2026-12-10

## Goal

Make the fug standing in the sauna read as a room full of steam rather than
as a hint of one.

## Why there is anything to fix

Jake, 2026-12-10, from inside a full sauna: *the steam in the sauna should be
denser, thicker.*

Two things had made it thin, and only one of them was a judgment.

Spec 0242 took the room from 4.8 metres long to 7.2 that morning. `FUG` was a
flat count of 56 puffs, so the same steam was spread through half again as
much room and thinned by a third. Nobody decided that.

The other is spec 0223, which is where 56 came from. A puff was a squashed
sphere then, and in a room 2.7 metres wide your head is inside them, so what
read was the shape of each one. The only way out of that was fewer and
fainter, because a sphere has an edge and more of them is more edges.

## Behavior

`FUG_PER` is puffs a cubic metre, so the fug follows the room. 4.5 of them,
against the 1.8 the old flat count worked out at in the old room.

A puff is one of spec 0241's faces, square to the eye, on the same four
textures and the same self-lit path the tub's steam uses. That is what lets
the count go up: there is no edge on a soft face to count, so twenty of them
in a line is twenty veils and not twenty balls. It is also what makes them
affordable, per blitzkit spec 0147: the whole room measures 2.4 ms of GPU a
frame with the steam at full.

`FUG_MOST` is 0.068, up from 0.060, on top of two and a half times as many of
them.

What this leaves is a room you cannot see the far end of when it is full,
which is thirty seconds after the door is shut. Sitting on the high bench
with the room full, you can see very little at all. That is the top of the
room and the top of the room is where the steam is.

## Acceptance criteria

- the fug follows the room it fills — `spa::tests::the_fug_follows_the_room_it_fills`
- no puff of it has a shape you can walk round — `spa::tests::every_puff_of_the_fug_is_square_to_the_eye`
- it still fills from the ceiling down — `spa::tests::the_sauna_fills_from_the_ceiling_down`

## Out of scope

- The stove's own plume, which is spec 0241's and is a different thing: that
  rises off the stones and this stands in the room.
- How thick it gets. `FUG_MOST` is a judgment and it is Jake's.
