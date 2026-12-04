# 0165 Cloud with a body in it

**Status:** draft
**Date:** 2026-12-04

## Goal

A cumulus deck is lumps standing on it rather than a pattern painted on it, so
that what you see when you look up has an outline and a base and a top.

## Why there is anything to build

A deck is one shell with a relief on it, per spec 0153. A relief gives shading
and no edge, so from underneath the cloud is a flat sheet with light on it.
Jake, from 50 kilometres up: *the clouds look like they're faking depth.* And
from under them: *any intended depth or thickness isn't looking as such, they
look like thin layers with dark bands.*

What a cumulus is from outside is its outline. Nothing painted on a sphere has
one.

## The five drafts that were wrong

Written down because each cost a build and a shot, and because the thing that
was wrong with the first five was the same thing, which nobody saw until the
sixth.

| Draft | What it was | What Jake said |
| --- | --- | --- |
| 1 | lat/long grid of spheres | bunched at the poles, 62,000 in the garden frame, 9.47 ms |
| 2 | golden-angle spiral of spheres | *it looks like balls or balloons in the sky pretending to be clouds* |
| 3 | the same, shrunk | frogspawn: at their own spacing exactly they float apart |
| 4 | the same, widened, three sizes | *they look like grapenuts rolling aroud in the sky* |
| 5 | billboards with a cut outline, blended | *looks like nuggets still* |

Draft 5 took the hard edges off and changed nothing, which is what finally said
what the fault was. It was never the edge. Each lump stood in its own gap,
because the spiral spread lumps over the field one at a time, and each carried
its own round shading with a dark rim, which is an outline. A hundred outlines
are a hundred things however soft each one is.

## Behavior

**The spiral places bodies.** `sky::PUFF_BODIES` is 4,200 candidate places over
a shell, walked by the golden angle, which has no rows to bunch at a pole with.
A place whose field is under 0.40 or whose cloud is nothing stands no body. The
bound is under the thinnest cover `cuts_at` ever asks for, so what actually
comes and goes is decided every frame and this list does not move.

**A body is lumps with a base and a crown.** `sky::PUFFS_A_BODY` is ten to
thirty of them by how thick the field is under it. Each is thrown at a height
first and then out from the stem, the ring narrowing as it rises, so the shape
is a flat base with less and less above it. `PUFF_PILE` is 1.55, a power on an
even roll, so they pile toward the base: spread evenly, the bottom is a thin
ragged raft and the cloud has no base to speak of. `PUFF_LUMPS` makes the crown
out of smaller lumps than the base, which is the fractal: a body built of lumps
its own size is a lump.

**The base is flat and it is the deck's own height.** Every lump is lifted by
`PUFF_FOOT`, 0.42 of its own width, which is where its picture's alpha stops
rather than where its quad does. Lifted by half a quad instead, every lump
floats by a gap sized to itself, and lumps are different sizes, which is what
made a ragged base out of what is arithmetically a flat one. Jake: *the fluffy
clouds should have roughly flat bottoms, that matches how those clouds float
above a layer in the real world atmosphere.* That is the lifting condensation
level, one height for a whole sky, and a deck already is one height.

**They are blended, not cut.** `add_shell_mesh` puts a draw in the cloud deck's
own pass: depth tested, depth write off, after everything else see-through.
Spec 0018 rules out sorting, not blending, and the order among a deck's own
lumps is whatever the batch hands over. That holds up because every lump in a
deck carries one colour and one colour blended over itself gives the same
answer in any order. What the order can get wrong is the shading, and the
shading is gentle.

**And still cut, low and soft.** `puff_blur` cuts at 0.08 over a width of 0.70.
The width is the soft edge, which is what makes one lump run into the next.
The threshold drops the faintest tail of every lump, which is most of what the
blend would otherwise spend its time on.

**The face is a lump, not a ball.** `puff_face` is 128 by 128, eight of them, a
circle eaten by two-dimensional value noise over four octaves at 3, 6, 12 and
24 cells. The light is the field's own slope and it points the same way in
every face; the roll aims it at the sun. There is no rim term, which is the one
that drew the skirt. Taking the light out as well gives flat discs and a paper
collage, which was tried.

**Nothing of a lump reaches the corners of its quad.** The noise alone reaches
0.52 at the edge midpoints, which a hard cut at 0.5 threw away and nobody saw.
Soften the cut and it comes back as a faint pane hanging round every lump. A
window at the circle settles it at the source.

**A body is shaded as one thing.** `PUFF_BASE` and `PUFF_CROWN`, 0.60 and 1.72,
by how high a lump stands in its own body; `PUFF_SUNNY`, 0.34, by which side of
the stem it sits on against the sun. This is the other half of the nugget: the
lumps used to be lit one at a time and read as a heap of objects.

**And thinner where a cloud is thin.** `PUFF_WISP` takes a lump down by how far
out it stands, over a band so the inside of a body is not thinned with it, and
`PUFF_THIN` by how thin the field is under the body. A body every lump of which
hides the same share of the sky has one density and a hard silhouette.

**Nothing pops.** Two edges used to be a `continue`. Under `PUFF_UNDER`, about
a pixel and a half, which is what keeps the small ones from being the whole
cost where they cannot be seen; and under the frame's own cover threshold,
which sweeps across the sky on its own as the weather moves. Both shrink to
nothing over a band now, `PUFF_OVER` and `PUFF_EDGE`. Jake: *bits of the cloud
disappearing is jarring, they should at least fade out.*

**And they stop before the horizon does.** `PUFFS_REACH` is 120 km, shrinking
over `PUFFS_TAPER` of it, past which the painted sheet is the whole of the
deck. The same shape as `land::MAPS_FROM` and for the same reason.

## Acceptance criteria

Nothing in xanadu asserts over a scene's pushes, so this has none yet. It is a
draft for that reason as much as for the open ends below.

### Verified by hand

- The cumulus deck from just above its own base, which is where a flat bottom
  can be seen at all. — `./stand 0 38500 0 38501.5 20 -2 1220 --seed 123124
  --radius 213451 --day 2000 --clouds cumulus`, with `PUFFS=1`.
- From the garden, looking up through it. — `./stand 0 2 0 3.5 20 25 1220
  --seed 123124 --radius 213451 --day 2000`, with `PUFFS=1`.

## Out of scope

**It is behind `PUFFS` and is not on.** The deck still draws its painted sheet
for everybody else, and this stands on top of it. Turning it on is a separate
decision with the cost below behind it.

**Cost.** From the garden with all three decks: 5.91 ms of work, 9.17 at the
ninety-fifth, 9.42 worst, against spec 0153's budget of 8.33. With the cumulus
deck alone, 7.02, 7.23 and 7.30. Measured one sample each on a `--day 2000`
sky, so the ninety-fifth is the number to watch and not the mean.

**The pane.** A dark quad hangs at the top of the garden frames at this pose.
It is in the frames taken before any of this work and it is gone under
`--clouds cumulus`, so it belongs to the stratus or the cirrus deck and not
here. Open.

**The whiter lumps against the darker.** Jake: *the whiter clouds should blend
better with the darker ones.* Open.
