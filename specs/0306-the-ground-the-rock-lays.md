# 0306 The ground the rock lays

**Status:** implemented
**Date:** 2026-12-19

## Goal

Everything the rock lays flat round the building has things growing on it:
the terrace behind the garden, where spec 0303's ruined hall stands, and
the strip round the rest of it. Thirteen hundred square metres that were
turf and nothing else.

## Why

Jake has reported this twice, a fortnight apart, in two places, and both
times it was the same rule.

2026-12-18, standing at the rock's north-west corner: *the grass abruptly
changes pattern.* What changed was not the pattern. One side of the line
had tufts, flowers and leaf fall on it and the other had none. That was
the lawn over the bath house, and `padded` was written for it.

2026-12-19, *bare turf next*, of the terrace behind the garden. Same line,
different stretch of it.

**The rule is `open`, and it has been a half plane since the field was
built.** `field::open` is `at.x < starts(reaches)`, the garden's west
face, and the field sows nothing east of it. That was right while the only
thing east of it was the building. Spec 0136 then gave the building a rock
to stand on, which reaches `base::OUT` past it on every side, and spec
0303 put a hall on the largest piece of that. The rock's own top is turf,
laid by `base::shelf` and drawn by `base::level`, and the field has never
sown a square metre of it.

The pieces, by area: the terrace north of the garden is 971 m², and six
other pieces round the south and east of the building come to 349 more.

## The thing that decides the whole of it

**The pad is cut once and handed down, not asked a plant at a time.**
`field::Pad::of(room)` is `base::shelf`, which subtracts every room, lid
and hole out of the rock's rectangle, together with the stone standing on
what is left. `Arcade` cuts one in `new` and hands a reference to `cover`,
which is the same hoist `sown_cells` already is and for the same reason:
`cover` is asked thirty-nine times a cell, and a cell is eight metres.

**And the stone is a list, not another named thing to avoid.** Spec 0270
put blades of grass through the garden's west wall; the answer then was a
rule about that wall, `field::in_the_wall`, which reads `garden::west_wall`
by name. The garden's north wall stands on this pad in exactly the same
way, and so does the ruin, and so would the next thing built out here.
`Pad::of` asks the building what it has standing on the pad instead:
anything of the plan, the roofs or the ruin whose footprint laps a piece of
the pad and whose top is above it.

The height matters as much as the footprint. The baths run seven and a half
metres under the pad's own rim, and read as stone that room would have shut
off the ground above it.

## Behavior

- Flowers, tufts and leaf litter grow on the pad, at the pad's own height
  and upright in the building's frame, which is what `Stood::pad` has meant
  since 2026-12-18.
- Nothing grows inside the stone standing on it.
- **No trees.** The big piece is a ruined hall's yard and the rest is a
  strip a few metres wide against the building's walls; a wood in either is
  not what the ground is. `trees` is untouched and still asks `bears`.
- Nothing about the field out in the field changes. `open`, `bears` and
  `roofed` are as they were.

## Acceptance criteria

- The largest piece of the pad, which is the terrace, has more than a
  hundred things growing on it, each at the pad's height rather than the
  globe's. — `field::tests::the_rocks_own_ground_is_sown`
- And nothing standing on the pad is inside stone. —
  `field::tests::nothing_on_the_pad_grows_through_stone`
- Nothing of the field is indoors, which now means out in the field or on
  the pad rather than west of one line. —
  `field::tests::nothing_of_the_field_is_indoors`

### Verified by hand

- The yard inside the ruin reads as a ruin's yard rather than a lawn. —
  stand in it and look.

## Out of scope

**The edge where the terrace meets the meadow.** It is the rock's north
skirt, ten courses of dressed stone, and a stair between a yard and a field
is a boundary rather than a seam. Nothing is hidden there.

**Moss and weeds at the wall feet.** `ruin::moss` already climbs the
standing wall. Whether the stone lying in the grass wants its own growth is
a look, and Jake's.
