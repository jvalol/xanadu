# 0236 — The water should light the walls

**Status:** implemented
**Date:** 2026-12-09

## Goal

The light a lit pool throws on the walls around it: a moving net of bright
threads rising from the coping and dying out as it climbs.

## Why there is anything to fix

Jake, 2026-12-09, with a photograph of an indoor pool at night: *the walls
should have lighting from water reflections like this.*

The baths run 33 by 84 metres. The pool is 25 by 50 of that and stands 4 m
off each long wall, so there is 50 m of wall at arm's length from lit water
with nothing on it at all. The room's own sconces threw their own pools of
light and the water threw none, which is the one thing that says the big
dark shape in the middle is water rather than a floor.

The engine has no light that carries a picture. `SpotLight` is a cone with
a colour and two angles, and nothing in `blitzkit` projects a texture from
a lamp. So this is drawn rather than lit: a sheet standing 3 cm off each
wall, painted with the net and given light of its own.

## Behavior

`spa::caustic_at` gives one texel of the net: two ridged fields of
`churning` crossed, which puts the light on the folds of a rippled surface
the way a real caustic does, times a fade that counts down the wall.
`spa::caustic_face` paints that into a 192 square texture, repainted
`CAUSTIC_RATE` times a second. `spa::caustic_sheets` gives a sheet for
every wall within `CAUSTIC_REACH` of a basin, tiling one turn of the
picture every `CAUSTIC_TILE` metres along the wall. Six of them: both long
walls take both basins, the near end wall takes the tub and the far end
wall takes the pool.

**From the coping and not from the water.** The water stands a freeboard
below the rim, and the rim, the dado and the piers all stand proud of the
wall. A sheet based on the surface spends its brightest band behind them:
the first build read as a strip of light hung along the sconces with the
water dark underneath.

**And the picture out of step with the stonework.** The piers stand every
`PIER_STEP` and jut `PIER_OUT`, which is three times the sheet's standoff,
so they cut the net into panels. At 3.4 m a turn against their 4.2, every
panel on a fifty metre wall showed the same turn and a quarter of the same
small picture, and Jake's clip of 2026-12-09 says so: *each wall panel
seems to have its own.* The length of the picture and the spacing of the
stonework are two questions that only happen to have similar answers, so
each says its own number. At 9.7 a turn runs across two and a third panels
and the wall takes five turns rather than fifteen.

**A wash, with threads riding on it.** Grain 2.6 and sharpness 3.8 painted
soft blobs a metre across, which read as damp, so the net went fine and
sharp. That was the other error: all structure and no light, thread then
dark wall then thread, which reads as something written on the wall rather
than something shining on it. Jake, on that build: *not quite as simply
elegant as the reference picture, the walls are doing too much.* A pool
lights a wall and then ripples it, so `CAUSTIC_WASH` of the band is plain
light and the threads ride on the rest, fewer and longer than they were.

**Wound to match its own normal.** Winding and normals are decided by the
same choice and are not the same thing, and a triangle wound away from you
is drawn nowhere. The first build wound every sheet the same way, which
with two walls facing across one axis was a guess, and the guess was wrong
for one of them: the sheets on the wall at `cellar::stair_foot` were culled
from every frame, so only one of the two walls this was meant to light ever
carried anything.

## Acceptance criteria

- the net is brightest at its foot and dies as it climbs — `spa::caustics::the_net_is_brightest_at_its_foot`
- the threads stand clear of the wash, and most of the band is the wash — `spa::caustics::the_threads_stand_clear_of_the_wash`
- every sheet stands clear of its wall and inside the room — `spa::caustics::every_sheet_stands_clear_of_its_wall_and_inside_the_room`
- every sheet faces the room it is lighting — `spa::caustics::every_sheet_is_wound_the_way_it_faces`
- the picture is not in step with the piers that cut it — `spa::caustics::the_picture_is_not_in_step_with_the_piers`
- it moves — `spa::caustics::the_net_is_never_the_same_twice`

  Spec 0263 changed what span the test looks over, from one cut ahead to a
  quarter second. The claim is unchanged: a caustic that holds still is
  wallpaper. What changed under it is the rate, and a cut is a sixtieth of
  a second now rather than a sixth.


## Out of scope

A net on the ceiling. A real pool throws one up there too, and the baths'
ceiling is 4.12 m over the water, which is nearer than either end wall. It
is left out because spec 0237 lights it instead, with lamps rather than a
picture: the ceiling over both basins carries the water's colour and none
of its movement. Whether it wants the movement as well is Jake's to say.

Whether the bubbles on the hot tub's foam carry a white highlight, which is
Jake's other note of the same evening and is not this.
