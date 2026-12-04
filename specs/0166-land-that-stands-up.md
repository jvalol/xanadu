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
is already the ramp, and nothing else has to know where a coast is.

`ASHORE` is how much of that field the ramp is spread over: 0.08, which is a
median of 8.4 kilometres of ground and 16.8 at the ninetieth, measured by
walking inland from every coastal sample on this seed. That is a mountain
front, three to six quads from sea to the full relief.

**Over a band and not over the field's whole range**, which is what it was and
what kept the world flat. Divided by `1.0 - SEA` the ramp read a median of
0.141 over the land and a maximum of 0.809: it took six sevenths off the
relief everywhere, and the ceiling it divided by is one the field never
reaches, since nowhere on this seed gets more than 0.357 above `SEA`. The ramp
only has to be nought *at* the water's edge. Staying small for a hundred
kilometres inland is a second claim, that a mountain needs high ground under
it, and it is false: the Himalayas stand on a foreland a couple of hundred
metres above the sea.

And it is why displacing the land moves no coastline. The ramp is nought where
`height` is `SEA`, which is exactly where spec 0161's cut puts the water's
edge, so every vertex at the shore stays where spec 0160 left it.

**The spectrum is a field of its own, coarser than anything it multiplies.**
`DRAMA_ROLLS` is 6 and 12 cells, read at `DRAMA_WIDE` of 0.5, so 223 and 447
kilometres on this world: a whole continent is gentle or dramatic together
rather than each peak deciding for itself. Stretched over the middle of the
field rather than read straight, because a sum of octaves sits in a hump about
its own middle and a straight reading gives middling drama nearly everywhere.

**Coarser than the belts, and that is a requirement and not a preference.**
Read at the same 112 kilometres the belts are folded at, it is a mask with
belt-sized structure of its own, and three fields at one size multiply to
blobs: the belt ran, the mask did not, and the mask won. A continuous crest
came out as a row of separate massifs.

**The shape is a belt with ridges standing on it.** A fold is nought along a
field's own middle contour, and a contour is a closed curve: it has a length
and no width. So folding one octave draws lines over the whole world by
construction, and that is the whole of how a range runs.

**One octave and not a sum of them.** Average two folds and the lines are
gone: where one contour is high the other is low, the mean is neither, and
what is left is a plaid of patches. That is what the first build of this drew.
Jake, of the best spot it could offer: *the range you showed me is nothing
like the appalachians, himalayans, rocky mountains.* The map of it said the
same thing in numbers, high ground in blobs twenty to forty kilometres across
with nothing joining them, and so does the control under the criteria below.

`BELT_ROLL` is 12 cells, so the contours are about 112 kilometres apart and a
belt is 50 to 100 wide. Those are the Rockies' numbers. `BELT_FROM` is a floor
of 0.5 under the fold and `BELT_SHARP` squares what is left, because the
fold's own mean is about a half and read straight it is high nearly
everywhere: a plateau with lines scratched on it. Cut and squared, 47 per cent
of the land is under a hundred metres and 13 per cent is over two kilometres.
Earth's own figure for the second is about ten.

**The ridges multiply the belt rather than averaging with it.** `RIDGE_ROLLS`
is 24, 48 and 96 cells, 56 down to 14 kilometres, summed, so they are the
plaid, and inside a belt a plaid is what is wanted: spurs and side valleys
crossing the run of it. Averaged, they would be a vote on whether there is a
range here at all, and three finer folds outvote the one that knows.
`ROUGH_LOW` is 0.45, the share of a ridge that survives where they say
nothing, because a belt with a hole cut through it is not a belt.

`RIDGE_SHARP` is 1.6, a power over one, because a fold left alone is a roof
with as much ground going up as coming down; past one the crest draws in and
the valley floor spreads. `LUMP_SHARE` is 0.18 of hills rather than ridges,
gated by the belt like everything else: hills off the end of a range are
hills, and hills in the middle of a plain, at this mesh's resolution, are
noise on the corners of a triangle.

**Nothing finer than 192 cells, which here is seven kilometres.** The ball is
`world::SEGMENTS` by `world::RINGS` whatever size the world is, so a quad on
`--radius 213451` is 2.8 kilometres and a feature under three quads is a
feature it cannot draw. Asking for finer octaves does not give smaller hills,
it gives the same hills with noise on their corners. What that costs is in the
out of scope: at this quad a mountain is ten triangles across and reads as a
dune however the field is shaped.

**Nought inside the home cap.** `land::homed` is one where the building stands
and the band outside it is as wide again, so the garden runs out onto level
ground and the relief begins past it. Everything in xanadu that was ever built
stands in there, and a mountain through the baths is not a landform.

**A cliff is the steepest eighth of the land, and it is a colour.**
`land::CLIFF` is a rise over a run of 0.45, twenty-four degrees, which on this
ball is steep: a quad is 2.8 kilometres, and over 33,812 land samples the
median slope is 0.109, the ninetieth 0.517 and the steepest 1.454. It was
0.11 for the same 13 per cent before the belts went in, and moved by a factor
of four and a half when the distribution under it did, because it is read off
that distribution rather than chosen. Above it the ground is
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
- A range runs: the belt's own crest walks at least fifty times the width of
  it. — `land::tests::a_range_is_longer_than_it_is_wide`

Each of the four has had its control run: the ramp taken out puts 9.4 metres
of land at a shore cut for 0.12, the home cap taken out puts the ground 14
metres proud at the middle of the field, the ball's own normal in place of the
field's leaves nought of 115,921 leaning, and the four folds averaged that the
belt replaced walk two times their width where the belt walks fifty. Fifty is
a floor: the walk stops at 0.8 radians and the belt is still going.

### Verified by hand

- A range from the air, from the pole side. — `./stand`'s flight to
  `17391,5170,7794`, yaw 114, pitch -12, `--day 2000 --clouds none`.
- The same ground from above, where the cliffs read as a branching network
  rather than as patches. — the same place at 25 kilometres, pitch -70.

## Out of scope

**The mesh is the wall, and the field cannot climb it.** The ball is
`world::SEGMENTS` by `world::RINGS` whatever size the world is, so a quad on
`--radius 213451` is 2.8 kilometres. A 30 kilometre massif is ten triangles
across and shades as a smooth dome whatever the field under it says, which is
what the first shot of the belts showed: the right height, the right plan, and
a sand dune. A cliff cannot be vertical for the same reason, and what `CLIFF`
draws is the colour of one on the steepest ground there is.

Raising the tessellation was tried on this world, at 1440 by 720, and the
numbers are in the next spec's favour: a ridgeline and spurs where there was a
dome, 10.4 million triangles at 4.79 milliseconds of work and 7.25 at the
ninety-fifth against spec 0153's 8.33, and 443 megabytes of resident memory
against 389. What it cannot be is a constant: 480 was reasoned for a world two
kilometres round, where it is a cell four metres across, and 1440 there is
detail nobody can reach. The tessellation has to come off the size of the
world, which is its own spec.

**Snow on the tops.** `Kind::Ice` is cut from latitude alone, so a 3,000 metre
peak at the equator is as green as the valley under it.

**Nothing follows the relief but the ground.** The trees, the horizon and the
field's own scatter are all placed on the ball.

**Cost.** The map takes 0.58 seconds to build before this and the steepness it
now reads costs about 0.95 seconds a million texels, measured. The two relieved
balls are built once at startup.
