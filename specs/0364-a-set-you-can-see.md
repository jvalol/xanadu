# 0364 A set you can see

**Status:** implemented
**Date:** 2026-12-27

## Goal

Jake, having played a game at it: *I think the graphics could use a
lot of improvement.* Asked which, he named the pieces, the board and
table top, and the light and mood of the room, and said that if he
likes it we can look at extending it to the rest of the building.

## The pieces were floating

Nothing in this building throws a shadow except the gallery's two
middle lamps. Spec 0029's contact march is off here for a measured
reason, and every point light goes in with `casts` false, so a piece
standing on a square darkened nothing under itself and the whole set
read as pasted onto a picture of a board.

So the lamp over the board casts, while you are in that room. The
chess room is the one place in this building built around looking
down at something small, which is exactly where a shadow is worth a
shadow map.

**It goes in front of the gallery's two and not beside them**,
because the engine casts two and this would have been the third.
`worth_a_shadow` does not settle it: standing at the board the
gallery's lamps are still down the room and still worth a map by
that test, so the order in the list is what decides it. That was
found by printing what reached the push loop, after a first attempt
that changed nothing and a comment that confidently said why it
would not.

**And in the room, not over it.** `chess::holds` is a plan test,
which is right for the job spec 0358 wrote it for, and wrong for
asking whether an eye is in this room: it says yes to every eye
above it too. The glass room's own camera stands at 3.5 directly
over the chess table, so the board's lamp became a caster one
storey up and pushed one of the gallery's out of the cap. The gate
caught it with a quarter of `the_glass_room_is_drawn` moved, which
no amount of looking at the chess room would have found.
`chess::standing_in` is `holds` plus the storey.

**By the room you are in and not by distance**, which is the rule
the gallery's own two were picked by and for the reason written
beside them: a shadow that changes which lamp threw it as you walk
is the worst thing a room can do. Here the swap happens at the chess
room's threshold with the gallery behind you, which is the one place
it costs nothing.

## The pieces were chalk

They went in on `push_plain`, which is `aim::NO_SHINE`, so every one
of them was pure diffuse. A lathe's whole point is that the highlight
runs round the curve: the beads, the collars and the swell of a
bishop all shaded as one smooth fall of light, and a rounded thing is
the one shape where losing the specular loses the form.

`chess::WAX` is 40, which is broader than `aim::MATTE`, since
shininess is a power and a smaller number is a wider highlight. Wax
on close-grained wood is a soft sheen a couple of centimetres across,
not the pinpoint `aim::DULL` would give.

## The board was printed card

Each square was one flat colour on a table that has grain in it.
`carpet::boards` already had the answer for the floor and it is the
same answer here: one tone per square decided before any texel is
laid, because a square is its own piece of veneer, and grain running
down the board rather than turning at every square.

The grain is smoothed over three columns. A fresh number per column
is a texel-wide stripe and reads as corduroy; three averaged gives
bands a few texels across, which is what grain is. The swing is
narrower on the dark squares, since the same variation on walnut
reads as dirt. `SQUARE_PX` goes from 32 to 64, because grain at
thirty-two texels to a square is four lines and a stripe.

## The lamp was a white blob

`aim::fitting` multiplies a lamp's colour by about a third again, so
`study::SCONCE_COLOUR` came out (1.34, 1.10, 0.75) and the first two
channels clipped. The shade over the board rendered as a flat white
hexagon, the brightest thing in a room whose other light is a fire.

The garden's lantern had already found this and says so in its own
comment: the warmth has to survive the clamp rather than be put in
before it. So `chess::SHADE` cuts the blue rather than raising the
red. The light the lamp throws is unchanged; this is the shade you
look at, not the lamp inside it.

## Acceptance criteria

- The lamp over the board is one of the building's casters while you
  are in that room, and is not one while you are not. —
  `tests::the_board_lamp_casts_only_where_the_board_is`
- It is in front of the gallery's two, since the engine casts two. —
  `tests::the_board_lamp_casts_only_where_the_board_is`
- The light over the chess room is still one list, with the casting
  lamp in it rather than beside it. —
  `tests::the_board_lamp_casts_only_where_the_board_is`
- It does not cast from the storey above the table. —
  `tests::the_board_lamp_casts_only_where_the_board_is`
- Every square of the chequer is still the colour the rule says,
  with the grain on top. —
  `chess::sight::the_pieces_stand_on_the_squares_the_picture_draws`
- The room still draws. — `tests::the_pieces_are_drawn`

## What this does not do

**It does not turn the contact march back on.** Spec 0029's march
ripples along the bath house's ceiling fins, Jake reported that five
times in an afternoon, and `spa::tests::the_building_draws_no_contact_shadows`
holds it off. The comment beside that line predicted somebody would
add it back wondering why a room looks flat, which is exactly the
thought this spec started from. A real shadow map from the lamp that
is actually over the board is the better answer anyway.

**It does not touch the sconces, the study or the nook.** They share
`draw_a_sconce` and `study::SCONCE_COLOUR` with half the building,
and the brief was this room first.
