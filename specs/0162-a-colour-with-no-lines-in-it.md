# 0162 A colour with no lines in it

**Status:** implemented
**Date:** 2026-12-03

## Goal

The world map's colour is a continuous function of the fields the land kinds
are cut from, rather than a palette looked up on a kind, so the map's own
texel grid is not drawn in colour across every boundary but a coast.

## Why there is anything to fix

Spec 0161 made the coast a contour and left the colour where it was:
`far_tone` takes a `Kind`, and a kind is a bucket, so the map's rgb was a
field with five values in it. Bilinear filtering of a field like that is one
texel's worth of ramp between two flat areas, which from the air is the grid
again, in colour instead of in alpha. Jake, with a shot of a desert running
into a steppe: *do the colour too.*

Measured over the top level, a step of two texels moved the colour 108 of 255
at the ninety-ninth, against a median of nought.

## Behavior

**The colour is blended across every line `land::at` cuts at.** Desert
through grass to wooded over the wetness, the shore over the band of height
between the waterline and dry land, and the frozen cap over the latitude it
begins at, in that order, the cap last because `land::at` asks it first.

**`land::SOFT` is 0.04 of the wetness**, a quarter of the 0.16 that `DRY` and
`LUSH` are apart, so each line is a band 0.08 wide with a stretch of each
kind's own colour left in the middle. The field moves a median 0.003 of
wetness in a texel, so that band is about thirty texels across.

**`land::CAP_SOFT` is 0.01 of `y`**, which on a world 213 km in radius is
four and a half kilometres, seven texels of the top level.

**The shore keeps the band it already had**, `SEA` to `SHORE`, 0.025 of the
height field. Widening that would be widening the shore itself rather than
softening its edge, which is a decision about the world and not about the
picture.

**Nothing else changes colour.** Under `land::MAPS_FROM` the ground is still
one draw a kind wearing that kind's own tone and grain, as spec 0141 has it,
because a grain is a picture and a picture is per draw. What this blends is
the one place the ground is a picture rather than a set of draws.

## Acceptance criteria

- A texel of the map moves the colour at most 60 of 255 at the ninety-ninth, where snapping to a kind moves it over 90. — `land::coast::the_colour_ramps_across_a_kind`
- Where the fields are clear of every line, the map still carries that kind's own colour, grain and all. — `land::tests::the_map_carries_what_the_ground_wears`

### Verified by hand

- Jake's own frame: `./stand 33412.55 26234.50 -13594.56 26236.05 8167.8
  -40.6 658.2 --seed 123124 --radius 213451`. Before, the sand runs into the
  green in right-angled steps a texel wide; after, it is a gradient.

## Out of scope

**The worst texel.** Where the height field moves 0.027 in one texel it
crosses the whole of `SEA..SHORE` in one, and no band narrow enough to still
be a shore can ramp that. The ninety-ninth is what this is measured at and
the worst is unchanged.

**The near ground.** Under `land::MAPS_FROM` a kind boundary is still a
triangle's edge, per spec 0160. This is the map's rgb and nothing else.

**What the colours are.** Which tone each kind wears is unchanged; only what
happens between two of them is new.
