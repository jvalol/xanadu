# 0168 What a mountain wears

**Status:** implemented
**Date:** 2026-12-04

## Goal

High ground is bare stone and then snow, so that a mountain looks like one from
the air rather than like a green hill that happens to be tall.

## Why there is anything to build

`land::at` had no idea how high it was standing. It asks latitude, then the
waterline, then steepness, then rainfall, and a summit is none of those: a
6,698 metre peak measured on this seed came out `Kind::Grass` to the top, and
the whole of spec 0166's relief was drawn in the colours of the valley it
stands in.

Spec 0166 wrote this down as out of scope under the name *snow on the tops*,
and said why in one line: *`Kind::Ice` is cut from latitude alone, so a 3,000
metre peak at the equator is as green as the valley under it.*

It also made the crag line useless on its own. `CLIFF` reads a slope, so a
summit that happens to be rounded wore whatever the rainfall said, and of the
crag it did find, `CLIFF_LUSH` put 92 per cent under growth: 11.8 per cent of
the land was `Kind::Vine` against 1.0 per cent `Kind::Rock`. Jake asked for
*naked and vined cliffs* and got vined ones.

## Behavior

**Two lines, both in metres of relief.** `BARE_TALL` is 5 metres on the
home-sized world, 3,353 here, and `SNOW_TALL` is 7.5, which is 5,029. Over the
first the ground is `Kind::Rock` whatever the rain says; over the second it is
`Kind::Ice`, which is the cap's own kind and not a ninth one, a summit's snow
and a polar cap being the same thing to look at.

**Asked before the steepness and after the waterline.** A summit is bare for
being a summit. `CLIFF` still cuts the crags under the treeline, which is
where a crag that is not a mountain lives.

**They clear the thing they are drawn on.** Set at the land's own ninetieth
and ninety-ninth, 2,347 and 4,023, a tenth of the world is bare and a fiftieth
is snow, which sounds right and is not: all of that tenth is inside the belts,
so every mountain in the world was white to the valley floor and the only
green left was the plain. It was looked at and it was wrong. A line has to be
read against what a belt reaches rather than against what the land does.

**And they fall near the ice, not across the whole hemisphere.** `warmth` is a
smoothstep over `WARMS_OVER`, 0.6 of latitude above the cap `FROZEN` names, so
the two lines sit level through most of the world and come down to nothing
where the cap begins. A straight share of the latitude between the cap and the
green pole puts the treeline at 1,099 metres at the waist, where Earth's own
is nearer four thousand through the tropics.

**The band is a width and not a share.** `TREELINE_SOFT` is 0.6 metres on the
home-sized world, 402 here, the same either side of both lines. A share of the
line's own height goes to nothing where the line does, which is exactly at the
cap's edge, and a band of no width is a hard line: the map stepped 82 of 255
between texels there whatever the share was set to, which is how this was
found. Spec 0162's rule is that every line `at` cuts at is soft in the map, and
`land::treeline` and `land::snowline` are named once each so that `at` and
`blended` cut and soften the same two.

**Stone is darker than it was.** `Kind::Rock` goes from 0.52, 0.49, 0.46 to
0.31, 0.28, 0.26. A light grey beside snow is snow: with bare stone now under
the snowline on every summit in the world, the two read as one white mass.

**A flat world has none of it.** `relief` is nought when `world::round` is
false, so both lines are too.

## Acceptance criteria

- The map still carries the ground's own colour everywhere clear of a line,
  the two new ones included. —
  `land::tests::the_map_carries_what_the_ground_wears`
- And its colour still ramps rather than stepping on the texel grid. —
  `land::coast::the_colour_ramps_across_a_kind`

Both already existed and both failed when this went in, which is what they are
for. The second is the one that found the band.

### Verified by hand

Measured over 33,812 land samples of this world, the share of land each kind
covers: ice 33.0 per cent against 24.5 before, rock 4.0 against 1.0, vine 6.5
against 11.8, and the green kinds 42.4 against 48.7.

- A massif from the pole side, which is where the banding reads. — `./stand
  96261 -17772 -32285 -17771 111.8 -26.5 1500 --seed 123124 --radius 213451
  --day 2000 --clouds cumulus`.
- The world from 38 kilometres, for how much of it is white. — `./stand 0
  38000 0 38001 -7.8 -30 1500 --seed 123124 --radius 213451 --day 2000
  --clouds none`.

## Out of scope

**A third of the land is ice.** Most of that is the cap spec 0161 already
drew, and the rest is the band above it where the two lines have come down to
nothing. It looks right from 38 kilometres up. Whether a world should be that
white is Jake's.

**Snow is the cap's own picture.** A summit's snow and a polar ice sheet wear
one grain, which at the size a quad is here nobody can tell apart.

**Nothing moves with the weather.** The lines are latitude and height, so a
snowline does not climb through a summer. `--day` moves the sun and not the
season.
