# 0250 — The storm stays outside

**Status:** implemented
**Date:** 2026-12-10

## Goal

Keep the lightning out of the baths.

## Why there is anything to fix

Jake: "lightning shouldn't reach the swimming room", and then the rule
behind it: "lightning shouldn't reach any space that doesn't have windows
or open walls or ceilings."

Spec 0016 put the flash on the sun rather than on the ambient so it could
not get indoors, the sun being shadowed by the roof. That was the whole of
the gate, and it was sound while it was true.

It stopped being true. The sun no longer leans on the shadow: `main`
switches it off outright in any room `noise::Room::sees_the_sky` says has
none, because the map leaves a fringe along anything thin and the bath
house ribs rippled. The flash never followed, and because it is written as
`intensity = strength + flash` it put the sun back on in exactly the rooms
that line had just taken it out of, at the strike's own brightness.

Measured in the baths at one instant, with the strike switched off by hand
and nothing else moved: 11,325 pixels lifted by up to 19 of 255, over the
whole frame rather than through a door.

## Behavior

`sky::flash_on_the_sun` multiplies the strike by how much of the sky
reaches where you stand, which is the number the sky's own fill already
rides, because how much of the sky reaches a spot is one question and not
two. One under the open sky, nought in a roofed room, wound rather than
switched so a strike seen from a doorway is a strike seen from a doorway.

The rule is the table the sun reads, so it is the whole building and not
the baths. Open: the garden, the field, and the hall, which looks into the
garden through its door. Closed: the nook, the stair, the cellar, the
baths, behind the wall, and the gallery.

Wound rather than switched, which is the fill's reason and not the sun's.
A roofed room has no sun either way so the sun's gate can flip; a strike
is on every surface at once, so stepping through a door mid-flash would
itself read as a flash.

The baths mid-strike are now pixel-identical to the baths with the strike
switched off by hand, by `same-picture`. The open sky takes exactly what
spec 0016 gave it, to the bit.

## Acceptance criteria

- a strike reaches a room no more than the sky does, and no room without a window, an open wall or an open ceiling takes any of it — `sky::tests::a_strike_does_not_reach_a_roofed_room`

## Out of scope

- The flash on the sky's own multiplier, `flashed`, which is the lit patch
  on the cloud deck. That is the sky being looked at and belongs to whoever
  can see the sky.
- Which rooms the table calls open. That is Jake's to read, and the entry
  worth looking at twice is the hall, which is open because of one door.
