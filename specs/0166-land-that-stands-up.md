# 0166 Land that stands up

**Status:** implemented
**Date:** 2026-12-04

## Goal

The ground of a round world has height in it: a ramp up from every shore, and
hills, valleys, mountains and ranges on top of that, with how dramatic they
are decided by the region rather than by one number for the whole world.

## Why there is anything to build

Nothing in xanadu displaced a vertex. `world::ground_mesh` and
`world::far_ball` both put every vertex at `normalize * out`, so the world was
a smooth sphere with a map painted on it, and every spec from 0141 to 0164 is
about what colour that sphere is.

The code already knew. `field::horizon` returns nothing at all on a round
world, and says why: *what a world this size might want in the distance
instead is its own question and Jake's.* This is that question.

Jake: *land should slope up from the shores. with variety, a spectrum between
gentle to dramatic. include naked and vined cliffs, valleys, hills, mountains,
and full mountain ranges.*

## Behavior

**`land::relief` is how far the land stands over the waterline, in metres.**
It is a product of three fields and not a sum, because each of them has to be
able to say no: a shore is low whatever shape is over it, a plain is a plain
however the ridges fall, and a valley floor is low in the middle of the alps.
Summed, every term is a floor under the other two and the world is one height
with texture on it.

**The ramp from the shore is the continental field's own height.** `land::height`
is the field the coastline is a contour of, so its distance above that contour
is already the ramp, and it is a ramp hundreds of kilometres long because the
field is cut from two octaves at 6 and 12 cells. Nothing else has to know
where a coast is.

And it is why displacing the land moves no coastline. The ramp is nought where
`height` is `SEA`, which is exactly where spec 0161's cut puts the water's
edge, so every vertex at the shore stays where spec 0160 left it.

**The spectrum is a field of its own, coarser than anything it multiplies.**
`DRAMA_ROLLS` is 6 and 12 cells, 223 and 112 kilometres on this world, so a
whole region is gentle or dramatic together rather than each peak deciding for
itself. Stretched over the middle of the field rather than read straight:
a sum of octaves sits in a hump about its own middle, so a straight reading
gives middling drama nearly everywhere and neither end of what Jake asked for.
Measured over 7,533 land samples of this world, the tenth percentile sits at
the floor of 0.18 and the ninetieth at 0.87.

**The shape is ridged noise, folded one octave at a time.** Value noise is
isotropic: a high place is round, the high place beside it is round, and
nothing has a direction. A range is the one landform that is mostly
direction. Folding the field at its own middle turns a contour into a crest,
and the crest runs as far as the contour did.

One octave at a time and not over the sum, because a sum of octaves is a hump
about its middle and folding that leaves a field near one nearly everywhere: a
plateau with cracks in it, which is what the first build drew. A crest in each
octave, and the crests of different sizes crossing, is what a range with spurs
off it is made of. `RIDGE_SHARP` is 1.6, a power over one, because a fold left
alone is a roof with as much ground going up as coming down; past one the
crest draws in and the valley floor spreads.

`RANGE_ROLLS` is 24 to 192 cells, which here is 56 down to 7 kilometres. A
quarter of the field is lumps rather than crests, at the two finest of those,
so a range is not every hill on the world.

**Nought inside the home cap.** `land::homed` is one where the building stands
and the band outside it is as wide again, so the garden runs out onto level
ground and the relief begins past it. Everything in xanadu that was ever built
stands in there, and a mountain through the baths is not a landform.

**A cliff is the steepest tenth of the land, and it is a colour.**
`land::CLIFF` is a rise over a run of 0.11, six degrees, which on this ball is
steep: a quad is 2.8 kilometres, and over 7,533 land samples the median slope
is 0.032, the ninetieth 0.106 and the steepest 0.362. Above it the ground is
`Kind::Rock` or `Kind::Vine`, by whether the weather will keep a plant alive
on stone. `CLIFF_LUSH` is 0.34, under `DRY`, because rain runs off a crag and
the wetness that keeps a meadow green leaves one bare.

They are the seventh and eighth kinds and they share one new picture, which is
the argument spec 0141 already makes: a vined cliff is a naked one with
something growing on it, and what tells two kinds apart at a hundred metres is
the colour, which is per draw.

**The sea keeps the ball it had.** Spec 0160 draws the sea as the whole sphere
and cuts every land over the top of it, so one mesh cannot carry both: the
water has to stay at the waterline. `land::relieved` is the land's own copy,
lifted, and `land::far_relief` is the same for the far ball past
`land::MAPS_FROM`, which is two draws of one mesh and now of two.

**A lifted vertex is given the field's own normal.** With the ball's normal it
is flat: all the shading says is which way round the planet the vertex is, so
the relief shows in a silhouette and nowhere else, and from above there is no
silhouette. Measured over a quad and not over a metre, because the mesh cannot
hold a slope finer than its own quad and a normal read finer than that is
shading the field rather than the triangles.

**And the ground you stand on comes with it.** `field::patch_at` is lifted by
the relief under your feet. Level and not tilted: the patch is 12 metres
across against a quad of 2.8 kilometres, so the steepest ground the ball can
draw falls about a metre across it, and tilting it would mean every walk out
here running in a frame of its own.

**`land::over_the_land` is how far up you are, and the handover reads it.**
`world::over_the_ground` measures from the ball, which is the sea, so standing
on a 1,700 metre mountain read as 1,700 metres up: over `MAPS_FROM`, and the
ground under your boots would be drawn as the world map instead of the grain
it is made of.

**A flat world has none of this.** `relief` is nought when `world::round` is
false, the relief being a displacement of a ball that a flat world does not
have, and the two cliff kinds therefore do not exist there either.

## Acceptance criteria

- The relief is nought at the waterline, so displacing the land moves no
  coastline. — `land::tests::the_shore_is_where_the_relief_begins`
- And nought over everything the building stands on. —
  `land::tests::the_ground_the_building_stands_on_is_level`
- Every vertex of the lifted ball is out along its own ray and no lower, and
  the normals have turned with it. —
  `land::tests::the_lifted_ball_stands_on_the_flat_one`
- Every ground this world can hold is on it, which is six flat and eight
  round. — `land::tests::the_world_has_more_than_one_ground_in_it`

Each of the three has had its control run: the ramp taken out puts 9.4 metres
of land at a shore cut for 0.12, the home cap taken out puts the ground 14
metres proud at the middle of the field, and the ball's own normal in place of
the field's leaves nought of 115,921 leaning.

### Verified by hand

- A range from the air, from the pole side. — `./stand`'s flight to
  `17391,5170,7794`, yaw 114, pitch -12, `--day 2000 --clouds none`.
- The same ground from above, where the cliffs read as a branching network
  rather than as patches. — the same place at 25 kilometres, pitch -70.

## Out of scope

**A cliff is not vertical and cannot be.** The ball is `world::SEGMENTS` by
`world::RINGS` whatever size the world is, so a quad on `--radius 213451` is
2.8 kilometres: the steepest face the geometry can carry is one quad's rise,
and what `CLIFF` draws is the colour of a cliff on the steepest ground there
is. A real face, and a hill under a kilometre, want a mesh near the eye at its
own resolution, which is its own spec.

**Snow on the tops.** `Kind::Ice` is cut from latitude alone, so a 3,000 metre
peak at the equator is as green as the valley under it.

**Nothing follows the relief but the ground.** The trees, the horizon and the
field's own scatter are all placed on the ball.

**Cost.** The map takes 0.58 seconds to build before this and the steepness it
now reads costs about 0.95 seconds a million texels, measured. The two relieved
balls are built once at startup.
