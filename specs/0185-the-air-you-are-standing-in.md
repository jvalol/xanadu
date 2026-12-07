# 0185 The air you are standing in

**Status:** implemented
**Date:** 2026-12-07

## Goal

Open ground ends in a horizon instead of a cut edge, on any world this one
is set to.

## Behaviour

Standing out of doors, the arcade hands the engine the air between the eye
and everything it is looking at: the sky's own colour, and a density per
metre. Spec 0140 covers every solid surface by `1 - exp(-d * a_metre)` of
it.

**Why there was none.** Spec 0122's air is drawn as a shell at the top of
the air, and `sky::aloft` gates it so it only appears once you are outside
that. On a world 213 kilometres in radius the air's top is 112.7 kilometres
up, so from the ground through all of flight there is no air at all. The
shell was never wrong about this. Its own commit says it: *the air shell is
only drawn from above its own top, so nothing standing in the arcade sees
any of this*, written as a reassurance that thinning `DENSEST` moved no
reference.

What that left, measured from 80 metres over the big world looking out at a
horizon 5,844 metres off: the scatter stops at `field::FILLS_NO_FURTHER`,
500 metres, and the 111 rows of picture between there and the curve held two
distinct colours. From two kilometres up, 388 rows, half the frame, were one
colour exactly. The sky met the ground in a single pixel, 100, 144, 231 then
40, 50, 18, at three sampled columns.

**One number, and it is the look rather than the density.** A horizon grows
as the root of the radius. A density fixed per metre puts 0.85 of air at the
213 kilometre world's 813 metre horizon against the arcade's 0.20; `DENSEST`,
which falls straight with the radius so that the column reads the same from
orbit over any world, puts it at 0.03. Neither is one thing. What a horizon
should look like does not depend on how big the world behind it is, so
`sky::HAZES_BY` names the share of the horizon that is air and the density
falls out of it: `-ln(1 - HAZES_BY)` over the standing horizon.

A tenth. 0.20 was asked for first, off a table of optical cover, and optical
cover is not what it looks like: the mix happens in linear light, where one
per cent of a bright sky over dark grass is four levels of output. Three
rungs at the `horizon` reference's pose with everything else held, and the
same three from 80 metres over the big world. At 0.20 the field is pale blue
with no colour left in its trees; at 0.05 most of the big world's flat ground
survives. Jake, with the six: *0.10 it is*.

**The standing horizon and not the one you can see from here**, so the
density is one number a world. Off the eye's own horizon it would fall as
you climbed and the ground below would clear as you went up. What climbing
buys is seeing further through it.

**It hands over to the shell by arithmetic.** `sky::haze_a_metre` is thinned
by `sky::thick`'s own `(1 - up)` curve, which is nought at `sky::air_up`, and
`sky::aloft` opens there. Neither knows about the other.

**Out of doors, which is not `sees_outdoors`.** The term reaches every solid
surface in the frame and nothing can tell the engine which of them the
weather is in front of, so the question is about the eye.  `sees_outdoors` is
true in any room with a window, and taking it put the outside air inside the
building: the baths moved by a mean of 8.9 levels a pixel, the hall by 4.8.
`room::out_of_doors` asks what is over the spot you are standing on.

**And not in Valhalla's hall.** `out_of_doors` asks what is over you out of
`room::solid`, which is the arcade building and nothing else, so every
roofed place in this world that is not the building reads as open sky. The
hall at the top of the bridge is the one that exists, and it moved by a mean
of 5.7 levels a pixel with the weather outside in it. `valhalla::inside` is
the clear air in there, already named for laying the rafters, so the gate
reads that fact again rather than keeping a second list of what is roofed.

The colour is `sky::what_the_air_lends`, which the dome, the shell and the
haze all read, so the ground at the horizon and the sky over it cannot
disagree. It is the colour you see and not the one the dome is handed:
`sky::gives_off` divides the engine's fill back out, and the first build
handed the haze that, putting the horizon at 244, 255, 255 against a sky of
125, 157, 224 with two channels pinned. Three levels across the join now.

## Acceptance criteria

- The horizon is `HAZES_BY` of air on this world and on three others, one of them a metre through. — `sky::tests::every_world_s_horizon_is_the_same_share_of_air`
- A flat world is given none. — `sky::tests::every_world_s_horizon_is_the_same_share_of_air`
- The haze is gone at the top of the air and the shell has not started below it. — `sky::tests::the_haze_hands_over_to_the_shell`
- Indoors is unchanged. — `tests::the_baths_are_drawn`, `tests::the_hall_is_drawn`, `tests::the_cellar_is_drawn`, and `tests::the_hall_inside_is_drawn`, which is Valhalla's

### Verified by hand

- Open ground ends in a horizon. — the 18 round references, blessed together, and six frames off the ladder: `--radius 213451 --fly --day 2000 --pose -300,80,0,80,270,-6,1700`.

## Out of scope

**Anywhere else roofed.** The gate is the building, by `out_of_doors`, plus
Valhalla's hall by name. Nothing else in this world has an inside to stand
in. Elysium has not been looked at: no reference pose stands there and
`noise::Room` names no part of it, so what `out_of_doors` says over there is
unchecked.

**A doorway.** Stood outside looking into the hall, the hall's far wall
takes the air between you and it. At a few metres that is one per cent.

**The cloud decks.** Spec 0140 does not reach `fs_sky`, so a deck takes no
haze. On the big world the stratus deck stands 20 kilometres up, which is
further than the ground reaches, so what it costs is a deck that reads
nearer than the ground under it.

**Folding this into `DENSEST`.** The limb from orbit and the horizon on foot
are one ray at two slants and one number cannot do both, which is the whole
of the paragraph above about what each puts at a horizon.
