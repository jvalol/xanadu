# 0421 The glitter lingers on the head

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake: *the sparkles should linger after the segment lands, it's a nice
effect. i want to use it even when not actively laying a section.*

## What was wrong

Spec 0412 hung the patch on `laying` and nothing else, and spec 0416
eased it out over the last fifth of that. So the glitter existed for the
six seconds a span winds out and the head stood bare the rest of the
time, which is nearly all of it: you see the effect five times in a run
and never when you are standing on the thing looking at where it stops.

## What it does

The head wears `PUFF_RESTS` of the glitter whenever the bridge is
unfinished, whether or not a span is moving. A lay takes it from that up
to the whole of it over `PUFF_FADES`, as before; when a span lands it
settles back over `PUFF_LINGERS`, three seconds, on the same smoothstep.
A finished bridge wears none, since there is nothing left to grow.

`PUFF_RESTS` is 0.45 and it was picked by eye, from the bridge foot, at
0, 0.25, 0.45 and 0.70.

## Only `dense` is scaled, not `cover`

The first build scaled both, and at 0.25 and 0.45 the cloud drew
absolutely nothing while 0.70 drew a patch: under about two thirds
coverage the layout has too little of the field to place a puff at all,
so the knob had a cliff in the middle of its range and three of the four
looks on offer were the same look. With `cover` left alone and only
`dense` scaled, the three read as three thicknesses of one thing, which
is what was wanted.

## It waits for the first span to be earned

`reach` gives the bridge one span before anything is earned, so a fresh
game has a stub standing out over the void, and the head of that stub is
207 metres from the pond. A glitter that stands all the time stood
there: the pond's reflection went pale and the sky over the village
moved, in eighteen picture tests of rooms with no bridge work in them at
all.

So nothing is lit until a span is owed or laid. It is the same sentence
as the finished case at the other end: the glitter says the road is
being built, and a road nobody has earned a span of is not being built
yet.

## The cloud that was being dropped

This is what surfaced the engine's cloud limit. Xanadu pushes the
glitter before the sky's own clouds, and the frame kept four: with the
glitter always standing, a sky deck went missing and twenty picture
tests moved at once, the zenith by 24% and a pond's reflection by 22%.
Fixed in the engine, spec 0172, which carries five.

## Acceptance criteria

- A head that is standing still wears the glitter, and a finished bridge
  does not. — `bridge::tests::the_glitter_stands_on_a_head_that_is_not_moving`,
  `bridge::tests::no_cloud_stands_over_a_bridge_that_is_not_growing`
- Nor does a bridge with no span earned. —
  `bridge::tests::the_glitter_waits_for_the_first_span`
- A lay brings it up from what a resting head wears rather than from
  nothing. — `bridge::tests::the_glitter_comes_up_without_a_step`

## Verified by hand

    ./target/release/xanadu --pose "-20.85 -0.02 15.15 1.53 -90.0 8.3 3.0" --spans 2 --owed 4 --fly --god --record /tmp/xanadu.play
