# 0182 A deck has a depth to fly through

**Status:** implemented
**Date:** 2026-12-06

## Goal

Flying down through a cloud layer goes through cloud, rather than cutting from
cloud to ground between one frame and the next.

## Why there was anything to fix

A deck is one painted sheet on a shell, so it has no thickness at all.
Crossing it takes the frame from cloud to ground in however far the eye moves,
and near a deck the eye is at the flight cap: 13,440 metres a second on a
world 213 kilometres in radius, 449 on the arcade's own ball, where the pace
stretches 13.4 times what it is standing in the garden. Two metres and twenty
metres respectively, and both of those are under a frame.

Measured over the arcade on 2026-12-06 as a frame mean of 0.7139 at 299 metres
against 0.6053 at 297, with the stratus deck at 300. The same crossing on the
213 kilometre world is 0.722 against 0.621 across twenty metres, which is spec
0180's step and is where this started.

**It is worse on the small world, not better.** That was the thing worth
checking first, since out on the big world the step hides wherever a puff lump
covers it, those being four to eleven kilometres through. Here they are 65 to
166 metres through and 190 apart, so you pass between them and cross a bare
plane: 0.7801 against 0.6029 twenty-eight metres off the pole, 0.7275 against
0.5994 eight hundred metres off it.

## Behaviour

`sky::in_the_cloud` says what the eye is inside: the colour of the cloud round
it and how much of it there is. `Arcade::draw_the_cloud` lays that over the
frame as one quad.

**How deep a deck is, is what the lumps already say.** `sky::deck_through` is
`puff_body` at its thickest on that deck's own shell, so the depth you fly
through is the depth you can see, and there is no second number saying how
thick a cloud is. On the arcade's ball that is 164 metres about a deck 300 up,
and on the 213 kilometre world 11.0 kilometres about one 20.1 up. Crossing
those takes 22 and 49 frames.

**How much cloud is at the eye's own place, and not how much is on the deck.**
`Overhead::cover` is one number for a whole shell, and fogging by it puts
cloud round you in the hole you are climbing through. This reads the field the
cover is cut from at the direction the eye stands in, through `shell_deep`,
which is the question `shell_cover` asks of a texel. Both halves stack the way
they draw. The spans behind that reading are held in a `OnceLock`: each is
four thousand noise lookups and the field is baked once from one seed, so only
the cover over it moves with the hour.

**A quad over the frame and not a ball hung on the eye.** A ball is what this
sky does for the sun and the moon and it is wrong here: it has a near plane to
clear and a far side to sort, and what is wanted is not a thing in the world
but the world seen through something. It goes under `draw_the_fold`, which is
a cut to black and has to win, and under the plate, the help being the thing
you most want in cloud. Outdoors only, like the decks.

`sky::BAKED_WITH` is the seed the sky is baked from, which was spelled in six
places in `main` and wanted a seventh reader.

**It costs nothing measurable.** Timed on 2026-12-06 as three interleaved
rounds of a long run against a short one, the first round discarded: inside
the cloud 35.32 ms a frame against 36.02 without the fog, and on the ground
11.04 against 10.84. The spread between two rounds of one build is 2.1 ms,
which is larger than either difference. One noise lookup per half per deck a
frame, against the shell's own four million texels, is why.

## Amended 2026-12-18: the wash is a colour the frame can show

Jake, after flying up off the bridge: *made a clip, found myself in an
impossible situation to navigate out of.* He had quit eleven hundred feet up,
inside the cirrus deck, with every direction a flat white fill and nothing in
any of them to steer by.

**The depth was not the fault. The colour was.** The alpha this spec computes
is right and always was: 0.215 at a deck's edge, 0.76 in the middle of the
stratus, 0.868 in the cirrus, which leaves between a tenth and four fifths of
the world showing through. What went over the frame was white at every one of
them.

The wash was handed its colour through `gives_off`, which divides the fill
out so that a mesh shader's own multiply puts it back. Every other cloud in
this sky is a mesh and wants exactly that. The wash is not: `draw_the_cloud`
lays it down as a flat quad, and `quad.wgsl` is two lines that return the
colour they were handed. So the fill was divided out and never put back, and
the wash came to between 3.3 and 4.7 in a channel. At 3.3 an alpha of 0.215
is already a clipped white, which is why the deck's thin edge whited out as
hard as its middle.

**The fill is a sky, so it is far more blue than red**, and dividing by it
does not only make a cloud too bright. It makes it gold: the stratus deck's
own cloud reads (0.86, 0.90, 1.00) and the wash read (1.00, 0.87, 0.60).

So the wash takes the cloud's colour straight, and is then brought inside
what a quad can show by dividing by its own brightest channel where that is
past one. Divided rather than clamped channel by channel, which is the same
white by another road: at (1.09, 1.14, 1.27) a clamp hands back white and the
blue in the cloud is gone.

## And some of the world always shows through

With the colour fixed, the thin edge of a deck reads as cloud and the thick
of one does not. At the cirrus deck's own middle the frame holds within ten
levels of itself at every pitch from straight down to straight up, which is
a lilac wall rather than weather, and it is where Jake was standing.

Giving the wash a bearing was tried first, since a cloud with the sun on one
side of it is a thing you can steer by. Asked at a look direction it moved
the frame seven levels across the whole range of pitch and came out pinker.
There is no cue in there to recover.

So `draw_the_cloud` lays the wash over no more than `sky::CLOSES_TO` of the
frame, which is two fifths. Jake's pick of the two he was shown: at 0.4 the
land's shapes come through well enough to steer by, and at 0.6 the frame is
as featureless as it was with no cap at all.

**A cap on the frame and not on the cloud.** `in_the_cloud` still answers
what the eye is standing in, whole, which is what the tests ask of it and
what `fogged_most_and_least` sorts directions by. Only the quad is capped.

## Acceptance criteria

- The thickest place on a deck fogs, and the clearest place on the same deck,
  at the same height and the same hour, does not. —
  `sky::tests::the_fog_is_where_the_sheet_is`
- Between one deck's top and the next deck's bottom the air is clear. — the
  same test, which found that `deck_up + deck_through` is two metres inside
  the cumulus deck on the arcade's own ball.
- A flat world has no deck, so there is nothing to be inside of. — the same
  test.
- The wash inside a cloud is a colour the frame can show, and is the colour
  of the cloud you are standing in rather than that colour with the fill
  divided out of it. —
  `sky::tests::the_wash_inside_a_cloud_is_a_colour_the_frame_can_show`
- And it never takes the whole frame: at the thickest place on a deck the
  quad carries the sky's own colour and `sky::CLOSES_TO` of its alpha. —
  `tests::the_cloud_reaches_the_frame`

### Verified by hand

- The crossing, as a ladder of poses, on both worlds.

      /Users/jake/Developer/blitzkit-project/target/release/xanadu --fly \
        --pose 0,300,0,0,0,-70,0 --seed 123124 --day 40 \
        --picture-to /tmp/in.png --picture-for 0.5

  The frame mean across 420 to 180 metres now runs 0.698, 0.736, 0.842, 0.936,
  0.963, 0.963, 0.937, 0.807, 0.601, 0.601, where the pair at 301 and 297 used
  to be 0.714 and 0.605. On the 213 kilometre world the pair at 20,120 and
  20,100 is 0.9626 both.

## Out of scope

**No reference holds the look of it.** The picture suite renders a `Scene`
and a camera, and the quads are a `Geometry` it never asks for, so nothing
drawn over the frame can be held by a picture: `draw_the_fold`'s cut to black
is in the same position and has been since spec 0133. Said here rather than
left to be found, because a deck that stops fogging would pass every test in
the suite.

That last sentence was true when it was written and is no longer. Spec 0183
holds the wash itself, by reading back the quad rather than by drawing it:
the colour the frame carries has to be `in_the_cloud` at the eye, and that
is as much of the look as a machine can judge. The part still true is that no
*picture* holds it.

**The sheet itself.** It is still a surface with nothing to it and still flips
from side to side as you cross it. What changed is that you cannot see that
happen through the fog.

**The lumps.** 4200 bodies over the ball is 190 metres apart here and 12.8
kilometres out there, which is why the big world's crossing hides inside one
and this world's does not. Making them denser is its own dial and its own
piece of work.
