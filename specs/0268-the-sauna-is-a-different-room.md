# 0268 — The sauna is a different room

**Status:** implemented

**Date:** 2026-12-11

## Goal

The pool's net does not play on the inside of the sauna.

## Why there is anything to fix

Jake, 2026-12-11, with a clip from inside the sauna: *the walls inside
the sauna reflecting the pool or hottub don't make sense, it's a
different room.*

He is right twice over. The sauna is shut, it holds no water, and from a
bench inside it you can see neither basin. What was on that wall was the
pool's caustic at full strength, over the timber and the benches.

Spec 0264 put one sheet on each wall of the baths, running the wall end
to end, which is what fixed the dead stripe between two basins' sheets.
The sauna stands in the corner against the east wall, 2.7 deep by 7.2
along by 2.4 tall, and that wall's sheet stands 3 cm off it, which is 3 cm
inside the sauna. So the sheet ran the length of the room straight through
the sauna and painted its inside wall.

## Behavior

A wall's net is cut round anything standing against that wall, which in
this room is the sauna and nothing else.

`cut_out` already takes a rectangle out of a rectangle, for the two holes
in the floor, and a wall is a rectangle in the same sense: how far along
it, and how far up it. The cut is the sauna's footprint by the sauna's
own height, so the sheet keeps the band over its roof, where the wall is
back in the baths and the light does reach. Cut over the whole height
instead and the fault is spec 0264's, 7.2 m of dead wall under the
cornice.

**The pieces carry their place in the wall's net** rather than starting a
fresh one. `caustic_sheet` took the length of the piece and ran the
pattern nought to that; two pieces of one wall would each begin at the
start of the pattern, and the band over the sauna's roof would run out of
step with the wall either side of it. It takes the corner of the net it
is now, as four numbers.

## Acceptance criteria

- every point of wall a bather can see carries net, and no point inside the sauna does — `spa::caustics::a_wall_is_netted_everywhere_but_behind_the_sauna`
- the net is on all four walls a basin reaches, in however many pieces — `spa::caustics::every_sheet_stands_clear_of_its_wall_and_inside_the_room`
- each piece is still wound the way it faces — `spa::caustics::every_sheet_is_wound_the_way_it_faces`

## Out of scope

The sauna's outside, which carries no net either and is timber rather
than tile. Whether a wall of timber in a wet room should catch the pool's
light at all is a question for the eye and not for arithmetic.

Anything else that might one day stand against a wall of this room. There
is one such thing and it is named.
