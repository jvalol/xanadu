# 0181 The sky over the arcade does not whorl

**Status:** implemented
**Date:** 2026-12-06

## Goal

Looking straight up from the arcade shows cloud, not a spiral with rings and a
bright eye in the middle of it.

## Why there was anything to fix

Spec 0138 maps a deck's shell as longitude against latitude, and says why: a
map like that crowds its texels toward the poles, and the arcade stands on one
of them, so the sky anybody actually stands under is the top rows of the
picture at their finest. That is true and it is still the right map. What it
also did was put every pathology of the mapping directly over the player's
head.

Spec 0153 lights a deck by a relief drawn off the same field the cover is cut
from: the slope of the field at a texel, read as a difference between its
neighbours. Two things about that reading go wrong at a pole, and both of them
drew.

**The slope along `u` was per texel and not per unit of sky.** A texel is
`sin` of its own slant as wide as it is tall, so one column either side is a
shorter and shorter arc the nearer the pole it is read, while one row either
side is the same arc everywhere. Three degrees off the pole a texel is a
twentieth as wide as it is tall, and the lean came out 0.0468 along the
picture's east against 0.5547 along its south, over a field that has no
direction it prefers. A lean with only a south in it points whichever way that
texel calls south, and round a ring that is every way at once. That is the
whorl.

**And a row past the pole was the row past the other pole.** `shell_at`
wrapped its rows the way it wraps its columns, so the neighbour one step above
the top row was the bottom row. The relief on the arcade's own zenith was the
difference between the two ends of the world: a lean of 0.9863 south where the
field over that cap is one value and the relief should lie flat. That is the
eye in the middle of the whorl.

Neither had been reported. Both were found on 2026-12-06 by standing over the
arcade and looking up, while chasing the step in spec 0180.

## And a radial hatching under it, the same afternoon

With the whorl gone there was a faint radial hatching left across the cloud
overhead, much fainter and still only there. It is not the relief, checked
with the relief flattened, and it is not the picture: it is the mesh. The
shell's columns all meet at the pole, so their spacing in the sky straight
overhead is a turn divided by `SHELL_ROUND` and nothing else. At 128 that is
2.8 degrees, which draws as the hatching. At 256 it is 1.4 and does not, and
512 looks the same as 256.

`SHELL_RINGS` is not in it. 256 round against 64 rings draws the same picture
as 256 against 128, so the rings stay at 64 and only the columns double.

Neither the hatching nor its going moved a single reference, which is what
`tests::the_zenith_is_drawn` is for: nothing in that suite looked up, so the
one place both faults of the mapping draw was the one place it did not look.

What that costs, three rounds each, interleaved, first round thrown away:
nothing measurable a frame over the arcade, 0.30 ms a frame from orbit against
that view's own 22.8, and 0.32 s at startup, which is the mesh being built.
Doubling both would have cost 0.35 ms over the arcade and 2.12 from orbit for
a picture no better.

## Behaviour

`shell_at` folds a row past a pole back from it and gives the column half a
turn, which is where that row is on the ball. The fold has the period of a
there-and-back, and a row inside the picture is left exactly where it was, so
nothing but a neighbour read off the edge moves.

`shell_lean` reads the slope along `u` `across` columns either side, where
`across` is one row's worth of arc rounded to whole columns, and divides by
what the rounding leaves. It is one column everywhere outside the caps, so no
texel below about 42 degrees of slant changes at all. Near the pole it is up
to a quarter of a turn, which at that slant is still a few thousandths of a
radian of sky.

The lean itself is written once, in `shell_lean`, because
`sky::tests::the_relief_and_the_cover_read_one_weather` reads it back with a
different weather and a second copy of the arithmetic there is a relief the
test agrees with and the sky does not.

**What moved.** Eleven round references, every one of them an outdoor view
with cloud in it: 13.4 per cent of the pixels of `sky-fair`, 9.0 of
`horizon`, 1.8 of `garden`. The cloud in them reads as rounded sheets with
their own shading where it used to carry hard white spokes. Nothing on the
flat world moved, no deck being drawn there, and nothing indoors.

## Acceptance criteria

- The relief three degrees off the pole leans as far along the picture's east
  as along its south, over a field with no direction it prefers. —
  `sky::tests::the_relief_over_the_pole_is_the_slope_on_the_ball`
- The relief on the top row, within a fiftieth of a degree of the pole where
  the field is one value, lies flat. — the same test, which is two sided
  because the cap had two faults in it.
- The relief the game hands the renderer is still the slope of the field the
  cover is cut from. — `sky::tests::the_relief_and_the_cover_read_one_weather`
- There is a picture of the sky straight up, on both worlds, so the next thing
  the pole does to it moves a reference. — `tests::the_zenith_is_drawn`

### Verified by hand

- Looking straight up from over the arcade, before and after.

      /Users/jake/Developer/blitzkit-project/target/release/xanadu --fly \
        --pose 0,60,0,0,0,88,0 --seed 123124 --day 40 \
        --picture-to /tmp/up.png --picture-for 0.5

  The same frame at another seed and another day puts the whorl in the same
  place, and a pose a thousand metres to the side on the default world, which
  is eighteen degrees of it, takes the whorl off the zenith with it. Both are
  what say it is the pole and not the weather.

## Out of scope

**The map.** Longitude against latitude stays, and so does the arcade standing
on its pole. Spec 0138 chose both and the reasons it gives still hold; what
was wrong was reading a slope across the picture as though it were a slope on
the ball.

**The step through a deck.** Spec 0180 holds that one. It was the same
afternoon's work and it is not this.
