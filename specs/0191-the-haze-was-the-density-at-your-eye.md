# 0191 The haze was the density at your eye

**Status:** implemented
**Date:** 2026-12-07

## Goal

Jake, with a clip of a flight down to a world 213 kilometres through: *the
planet becomes way too blue and loses the sense that there's any land*. From
26 kilometres up the whole ball was one flat pale blue with coastlines drawn
on it as thin dark lines, and nothing else.

## Behaviour

Spec 0185's `haze_a_metre` is the density of the air at the eye, and the
engine spends it on the whole ray: `1 - exp(-d * a_metre)`. That is a model
of air that is the same all the way along, which is what air is when you are
standing in it and looking across it. From up high it is not. Nearly all of
the air is near the ground and the rest of the ray is empty.

Two things went wrong with it and they compound.

### The column grew as the root of the world

`HAZES_BY` pins the density at the ground, a tenth of the standing horizon
being air. How much air there is in the whole column is then whatever the
column's height makes it, and that height was `air_up`, which spec 0148
makes a share of the radius. The density falls as one over the root of the
radius and the height climbs straight with it, so the column grows as the
root: the arcade's world comes to 0.51 optical depths and the 213 kilometre
world to 4.17.

`thick`, the air shell's own density, was given exactly this fault in spec
0174 and had it taken out by dividing by `world::scaled(1.0)`, which is why
its column is the same on every world. `haze_a_metre` was written after it
and did not get the same treatment.

### The density at the eye was spent on the whole ray

At 26 kilometres up, `(1 - up)` to `THINS` with `air_up` at 112 kilometres
is still 0.52 of the ground's density, and the distance to anything on the
planet is 100 kilometres and more. 0.83 of the face and 0.999 of the limb.

### What it is now

Two looks, two numbers, and the height falls out of the pair.

`HAZES_BY` is unchanged and still pins the density at the ground, so the six
pictures it was laddered against, the `horizon` reference and 80 metres over
the 213 kilometre world among them, do not move. `VEILS_BY` is new and says
how much of the planet's own face is air seen from above all of it. The
column is then named at both ends, and `haze_up` is whatever height puts
`VEILS_BY` in it at that density: 4.4 kilometres on the 213 kilometre world
and 0.5 on the arcade's, which is the same air by the only measure anybody
looking at it can take.

And what goes over to the engine is no longer the density at the eye but the
depth from here down to the ground over the height, which is that ray's own
mean. Straight down the sum comes to the column exactly, from any height and
on any world, which is why `VEILS_BY` means what it says. At a slant it comes
to that column times the slant, which is the limb. At the ground, where the
air really is the same all the way along, it is the density itself and
nothing has moved.

It over-charges a ray that does not come down: a cloud at your own height
fifty kilometres off is handed the air under you as well as the air between.
One scalar a frame is the engine's interface and that is the corner it puts
in.

### Where it ends

Carrying the column, it falls as one over the height and never reaches
nothing of its own accord, so spec 0185's handover had to be made explicit:
it is multiplied by `1 - aloft`, the same window that brings the shell in.
Below `air_up` the haze is the whole account of the air, above
`world::scaled(OUT_AT)` the shell is, and in between they cross-fade. The
old handover worked by both curves happening to die at `air_up`, which is
the kind of agreement this building writes down rather than relies on.

`VEILS_BY` is 0.15 and is a look, not a measurement. It is the number to
turn.

## Acceptance criteria

- `sky::tests::the_planet_wears_one_veil_from_every_height`, which sweeps
  the band from just over the air to `air_up` on the test's own world and
  then works the 213 kilometre world in arithmetic, the way the horizon
  test beside it works three worlds. Put the old curve back and the big
  world's face reads 0.52 of air from 6.6 kilometres up where this asks
  0.15.
- `sky::tests::the_haze_hands_over_to_the_shell`, which now sweeps the
  window and asks that the haze's share and the shell's never come to more
  than one column between them. Drop the `1 - aloft` and it reports the
  pair past one.
- `sky::tests::every_world_s_horizon_is_the_same_share_of_air` is untouched
  and still passes, which is the claim that the ground has not moved.
- No reference moves on either world. Every picture in the suite is taken
  from eye level or from inside, where this is the density it always was.

## Out of scope

**The sky dome from up there.** `aloft` does not open until `air_up`, which
on a 213 kilometre world is 112 kilometres, so at 26 kilometres up the sky
round you is still a day sky rather than black with a lit limb. That is spec
0137's own number and a separate judgement.

**Flying through the ground**, which Jake reported in the same message:
*then it ends up somewhere i can't explain*. It is spec 0192, found from a
`--where` track he flew after this was written: the flight outruns the twelve
metre patch that is the ground out in the field, and under it `field::underfoot`
takes the ground away altogether. The driven dives here that stopped at the
ground were at a spot where `land::relief` is nought, which is the one place
the fault does not show.
