# 0294 A brook across the way

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake: *village bridge*. A bridge wants something to cross, and the way to
the village crosses nothing: fifty metres of grass between the arcade and
the first house, with a gravel path drawn on it. So first the water.

## Behavior

**A brook, running north through open field, crossing the path once.**

It rises at the field's south edge and sinks at the north, and between them
it bows west. The two ends are absolute, off `field::starts`, and the bow is
a sine with two slower sines ridden on it so the line wanders rather than
arcs. It is 2.5 metres of water at the crossing, in a channel about 5 across
from lip to lip, with a berm either side where the ground comes back to the
field.

**The crossing is found, not chosen.** `crossing` walks four hundred samples
of the path and returns the share of each line where they meet, or nothing.
Written as a number it would be a second account of where two wandering
lines are, and both of them wander. The first build chose it and the brook
then ran alongside the path for a fifth of its length, which is a towpath.

**The land comes up, the water does not go down.** The field's drawn ground
is a surface with no hole in it, so a channel cut below it is a channel
nobody can see. `section(d)` gives the height at a distance from the lip,
with the bed at the field's own level and the lip a quarter of a metre over
it, and `shore` is found from it by bisection rather than written down a
second time. This is spec 0139's shape with its own numbers.

**Its own stir, because nothing crosses it.** The pond is stirred by its
ducks and its koi, which is spec 0129's note that what stops a pond being a
mirror is the thing crossing it. Nothing crosses a brook. `stirs` walks
eighteen pushes down the line at the water's own speed and wraps, so the
chop leaves the head and arrives at the foot and the eye reads a direction.

**No mirror on it.** A reflection is a whole pass over the scene, per engine
spec 0091, and what it buys the pond is the trees standing in the water.
This is two and a half metres across and what would fit in it is a piece of
sky.

**And nearly solid, where the pond's water is not.** `aim::FIELD_WATER` is
0.86 through, which over a pond a foot deep is a hint of silt and over five
centimetres of brook is the silt itself: at that alpha the whole run read as
mud with patches of sky on it. `brook::paint` takes the pond's colour and
holds the bottom back at 0.97. The colour is not a second account of
anything; only how much of the bed comes through is this brook's own.

## What this cost to find

**Every surface was carried onto the ball, and the drawn ground is the
ball.** A mesh is bent onto the world where it is drawn, so a mesh that also
curves itself in its builder is sunk twice. At the far end of this run that
is seventeen centimetres, against water five deep. The whole brook was drawn
and buried, with the tops of its banks showing as two pale stripes, and
every render for an afternoon looked like a stripe of different grass with
the path crossing it.

The pond does carry its own meshes, per spec 0136, and is right to: it sits
a few metres from the middle of the field where the ball has barely fallen
away. `village::path_mesh` lays the path flat and says so in a comment. The
path is forty nine metres long and is the closer precedent, and nobody had
written down which of the two a new thing should copy.

**And the ribbon was wound off the pond's ring with its axes swapped.** The
pond's ring runs round before it runs outward; this one runs along before it
runs across. The same four corners in the same order is the opposite facing
under that swap, so every face of every bank pointed into the ground and the
ribbon was drawn nowhere at all. The two sides also need opposite windings,
since they walk opposite ways across the run.

**The third one was the rows laid interleaved**, minus a half, plus a half,
minus a whole, plus a whole, with faces built between neighbours: every face
spanned the middle, so the bank was a pale lid over the water.

Three faults, all of them invisible in the same way, and the thing that
found each of them was pushing the mesh in a colour nothing else in the
field wears. A count of bright pixels found the first two. The third needed
a census of the colours actually in the frame, because a threshold picked
for a bright colour reads a dark one as nothing, and twice it reported
nothing where the mesh was in fact being drawn.

## What it cost to run

**The crossing is worked out once and kept, and the cut with it.**

`crossing` walks four hundred samples of the path and asks `along_it` of
each, which is sixty four samples of the brook apiece: twenty five thousand
evaluations of a line that cannot move while the game is running. Spec
0295's bridge reads it from its own `at`, and the field asks that of every
tuft and every tree it is deciding whether to sow. Jake, having walked it:
*the frame rate was wildly choppy*. Timed over three hundred frames at the
top of the rainbow bridge, the unremembered form is 23.5 seconds against
14.7, which is 29 milliseconds a frame on a budget of 16.7.

The water's cut is the same shape of mistake and was found looking for the
first: which faces of the grid are inside the run is a question about the
plan, and the plan does not move, but `water_mesh` was asking it again of
seventy thousand faces every frame. The cut is worked out once at startup
and the game keeps it; what is rebuilt each frame is only where the surface
stands. The grid went back to 160 cells with it, 320 having been reached for
while the cut was still at the waterline and the coverage was patchy, which
the cut at the lip had already fixed.

With both of them kept, the brook and the bridge together are 1.7
milliseconds a frame, measured the same way against a build with their draw,
their water and their keep-outs switched off.

## What the tests hold

- `brook::tests::the_way_to_the_village_goes_through_it` — the path is wet
  once, and for four metres rather than for a fifth of its run.
- `brook::tests::it_runs_in_open_field_the_whole_way` — clear of the
  village, the bridge, the pond and the field's own edge, asked at eight
  bearings round every step of the run.
- `brook::tests::it_rises_and_sinks_rather_than_being_cut_off` — the ends
  close over `SOAK` and the middle is at full width.
- `brook::tests::the_shore_is_where_the_bank_meets_the_water` — the
  bisection agrees with the section.
- `brook::tests::what_goes_down_is_the_water_and_what_comes_up_is_the_land`
  — spec 0139's rule, asked of this section.
- `brook::tests::it_is_laid_flat_the_way_the_path_is` — the top of the bank
  stands at the lip. A ribbon carried onto the ball as well as drawn on it
  comes out at 0.095 against a lip of 0.240, which is the fault above.

Every one of these was run against a broken copy and watched to fail.

## Hand verified

The look from the path, standing where the way to the village meets the
water, `scratchpad/brook-path2.png`: a grey-blue channel with chop on it
running away toward the houses, pale banks, the gravel crossing it. The same
spot before `brook::paint` is `brook-path.png` and is mud.

## Not in this

**The bridge.** This is the water it crosses and nothing more. The path
still walks into it.

**Anything living in it.** The pond has koi, ducks and lilies. This has
water.

**The field's grass inside the channel** is kept out by `wets` and the trees
by `shades`, both of them footprint rules copied from the pond's. Whether a
brook wants rushes along it is a question for whoever puts them there.
