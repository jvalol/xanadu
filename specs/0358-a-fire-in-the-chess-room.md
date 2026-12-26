# 0358 A fire in the chess room

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, straight after spec 0357 put the room up: *do the fireplace.*

## What was wrong

Spec 0357 named it in its own last section: nine metres by six and a half with
one table on a rug is a room with the furniture of a room a quarter the size.

Two other things were wrong and only showed up once there was somewhere to
stand and look. The ceiling over the room was the arcade's: a grid of painted
bars, tiles and lit panels, which is what spec 0012 hangs under every floor
slab in the building, and the wing's slab is one of them. And the two ceiling
pendants of spec 0114 that fall inside the new wall were what actually lit the
room, so the sconces and the shade over the board of spec 0357 were fittings
with no lamp in them. That is the fault the baths made, the other way round.

## Behavior

**On a side wall, not the far one.** The way in is the middle of the north
wall and the table is the middle of the room, so a fire on the south wall is a
fire you look at over a chess board. On the west wall, the room has two places
in it rather than one, which is what nine metres by six and a half is for.

**Built of blocks rather than coloured like stone.** The breast, the jambs and
the hearth slab take `carpet::stonework`, which is the cellar's own fireplace's
answer from spec 0007: courses that do not line up, blocks of different lengths
in each one, and no two the same grey. A grey box of the right shape reads as a
grey box.

**A mantel that oversails.** Proud of the breast by fourteen centimetres and
over it at each end by eleven. One box flush with what it sits on is a two by
four, which is what the pool table's rails were.

**The fire is the building's own fire.** Three logs laid across the opening on
`cellar::peg_mesh`, and `cellar::flames` over them, which is the shaped,
wandering mesh of spec 0007 rather than a slab: a fire made of slabs is a pile
of hot bricks, and the first build of this one was a flat orange wedge that
looked like plastic. Its light is `cellar::FIRE_COLOUR` at `FIRE_LIT` times the
same flicker, so there is one account in the building of what a fire is and
what it does to a room.

**Two chairs at it, facing each other across the hearth.** The same chair
`chess::chair` builds for the board, which already puts its back on a given
side, so the pair needs no new geometry.

**The arcade's ceiling stops at this room's wall.** `chess::clear_of` cuts the
room off the wing's slab, and only `room::lattice` asks it; everything else
about that floor is unchanged. `room::pendant_shades` drops the two shades that
fall inside the room. That list is read by the drawing and by the lighting
both, so one filter answers both questions.

**And the room lights itself.** `chess::lamps` is derived from the fittings:
the six sconces at their own shades and the lamp over the board at its. With
the arcade's panels and the wing's pendants gone the room went dark, which is
what said the fittings had never been lamps.

## Acceptance criteria

- Every log and the foot of the flames is inside the firebox.
  `chess::tests::the_fire_is_in_the_firebox`
- The two chairs at the fire leave room to get between them, and the
  fireplace with its chairs leaves the room its way past.
  `chess::tests::you_can_sit_at_the_fire`
- Nothing of the arcade's ceiling, and none of the wing's pendants, is over
  this room. `chess::tests::the_arcade_s_ceiling_stops_at_this_room`
- Every lamp in the room sits in a fitting you can see.
  `chess::tests::every_lamp_in_here_is_in_a_fitting`

## What this does not do

**Nothing stands on the mantel.** The cellar's carries a candlestick at each
end and a decanter, which is most of what says a shelf over a fire is a shelf
rather than a ledge. This one is bare.

**The breast is one width of blocks all the way up.** No lintel, no arch, no
chamfer on the jambs. The opening is a hole in a wall of courses.

**The partition is still plaster both sides and panelled on one**, from spec
0357, and there is still no chess game.
