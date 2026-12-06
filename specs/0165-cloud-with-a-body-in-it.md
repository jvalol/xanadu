# 0165 Cloud with a body in it

**Status:** built and behind `PUFFS`, which is off. The shape holds and the
colour was wrong until 2026-12-05. What keeps it off is four and a tenth
milliseconds of processor a frame against a budget of 8.33, measured under
Cost below.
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
| 1 | lat/long grid of spheres | bunched at the poles, 62,000 in the roof frame, 9.47 ms |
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

**A body holds its lumps.** `sky::puffs` returns `Body`, which carries where
it stands, how thick the field under it is and its alpha, and the `Lump`s it
is built of. It was a flat list of lumps each carrying its body's three
numbers, which is what let the draw read a body's question once per lump.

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

**A body is shaded as one thing.** Which way a lump faces is the way out of
its own body's middle, so a body is lit the way a ball is: the sunward flank
to `PUFF_SUNLIT`, 1.62, the far one down to `PUFF_SHADE`, 0.34, and the
terminator between them wherever the hour puts it. `PUFF_UNDER_SIDE`, 0.30,
takes the base below that, which is the one term the geometry does not give:
the light that would reach a cumulus base went in at the top and was
scattered away before it got down there. This is the other half of the
nugget: the lumps used to be lit one at a time and read as a heap of objects.

This paragraph named `PUFF_BASE`, `PUFF_CROWN` and `PUFF_SUNNY` until
2026-12-05, which is a height-in-the-body model the code stopped using and
three constants that have never existed under those names.

**And the colour it is shaded against is the deck's own**, which it was not.
A lump goes to `push_cut`, which marks it a sky mesh, and the shader gives a
sky mesh `base * (ambient * reaches + sun_on_a_sky)` with the sun term
nought. The sheet it stands on goes to `push_sunlit` through `sky::lit_as`
and so lands on the colour it asks for; a lump was handed that same colour
raw and came out times the ambient alone, which at noon is 0.15 to 0.29 of
it. What that drew is a sky of charcoal towers over a pale deck. It goes
through `sky::gives_off` now, that being the one for a surface the engine
shades with the fill alone.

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

- A body is ten to thirty lumps, and the field under it decides how many. —
  `sky::tests::a_puff_body_is_a_raft_with_a_crown_on_it`
- Its lumps pile toward its base rather than filling a ball. — the same
  test. `PUFF_PILE` at one puts the middle lump at 0.499 of the way up.
- Its crown is built of smaller lumps than its base. — the same test. One
  size throughout and it reads 0.800 against 0.800.
- No body stands where the field is under 0.40, the cut being the frame's
  job and not this list's. — the same test.

Each of the four was broken in turn and watched to fail on its own assert.

What this still has no criterion for is what the draw does with the data,
there being nothing in xanadu that asserts over a scene's pushes.
`Scene::instances` would answer it and no test here calls it yet.

### Verified by hand

- The cumulus deck from just above its own base, which is where a flat bottom
  can be seen at all. — `./stand 0 38500 0 38501.5 20 -2 1220 --seed 123124
  --radius 213451 --day 2000 --clouds cumulus`, with `PUFFS=1`.
- From the hall's roof, looking up through it. — `./stand 0 2 0 3.5 20 25
  1220 --seed 123124 --radius 213451 --day 2000`, with `PUFFS=1`.

## Out of scope

**It is behind `PUFFS` and is not on.** The deck still draws its painted sheet
for everybody else, and this stands on top of it. Turning it on is a separate
decision with the cost below behind it.

**Cost, which is what keeps it off.** Measured again on 2026-12-05, on the
world the arcade actually runs, from the roof pose above with all three
decks, three rounds interleaved off and on:

| | work | 95th | worst | gpu | between frames |
| --- | --- | --- | --- | --- | --- |
| off | 6.92 to 7.20 | 7.27 to 7.65 | 7.64 to 7.89 | 3.59 to 3.70 | 9.83 to 10.15 |
| on, before | 13.25 to 13.29 | 13.48 to 13.65 | 13.85 to 14.22 | 3.78 to 3.83 | 16.19 to 16.24 |
| on, by body | 10.99 to 11.23 | 11.30 to 11.55 | 11.60 to 12.22 | 3.74 to 3.80 | 13.96 to 14.20 |

Six and a third milliseconds, cut to four and a tenth by the culling below.
Spec 0153's budget is 8.33, so it is still three milliseconds over and still
off.

**And it is the processor and not the card.** The gpu column moves by two
tenths and the draw count by sixteen, from 482 to 498. What costs is
building the instances. The earlier numbers here, 5.91 and 9.17, were taken
on a world 213 kilometres in radius and are not the same measurement.

**What a frame threw away, counted.** Of the 380,581 lumps the roof frame
walked, 190,332 were the far side of the world and 141,379 were a body the
cover had closed. 48,870 were drawn, which is one in eight. Both of the
culls read a number that belongs to the body, and every one of the 141,379
went out on its body's `field`: not one lump in that frame was culled by its
own size.

So the cull is by body, and the body's own geometry is worked out once for
it rather than once for each of its lumps. What is left is 12,600 bodies
asked two questions and 48,870 lumps placed and pushed, which is the 4.1 ms
above. The three staged outdoor shots come back byte for byte what they
were, this throwing away only what was already thrown away.

**Where the rest of it is.** 1.5 ms is building and pushing the 48,870
instances and about 2.3 ms is what the engine then does with them. Both are
proportional to how many lumps are drawn, so the next lever is drawing
fewer, which is a change to how it looks and not an optimisation.

**The pane, which is the lantern's cap.** A dark quad hangs at the top of
these frames. It is `room::lantern_cap`, the stone lid over the roof
lantern of spec 0057: 1.92 metres across, 0.18 thick, standing on the hall's
lid at 5.11. The pose flies to 3.5 over a ceiling that is at 3.2, so the
camera is on the roof with the cap a metre and a half overhead. Drawing the
frame with the cap skipped leaves clean sky and putting it back puts the
quad back.

This note used to say the quad belonged to the stratus or the cirrus deck,
on the grounds that it was gone under `--clouds cumulus`. It is in the frame
under every deck and under `--clouds none`. Nothing to fix here: the cap is
what tells you there is a box up there, and the pose is simply parked under
it.

And the pose is not in the garden, which is the other thing this spec had
wrong. It is over the middle of the hall, where the lantern stands, and
`--where` at it says `room Hall`.

**The whiter lumps against the darker.** Jake: *the whiter clouds should blend
better with the darker ones.* Open, and the colour fix moves it rather than
answering it. `PUFF_SUNLIT` at 1.62 over a colour that already sits near one
puts the sunward flank past white, so what shading a lump has now is mostly
in its shaded side. The range on screen runs about 0.72 to clipped. Whether
that is the look wanted is Jake's, and the lever is one constant.
