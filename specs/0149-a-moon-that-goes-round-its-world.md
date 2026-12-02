# 0149 A moon that goes round its world

**Status:** implemented
**Date:** 2026-12-02

## Goal

The moon rides at a share of the world's radius, as the rest of the sky does
since spec 0148.

## Why there is anything to fix

`moon::ORBIT` is 760 metres, chosen against a radius of 318. Spec 0148 made
every other height in the sky a share of the radius and left this one, which
spec 0148's own out-of-scope says: a world 213 kilometres across had its moon
760 metres up, inside its own troposphere.

Nothing broke, because the only thing comparing the two is `garden::sky_far`
and that takes the larger. It was simply in the wrong place.

## Behavior

**`moon::orbit` is `world::scaled(ORBIT)`**, and `ring` and `ball` read it.
`ORBIT` stays what it was and stays the arcade's own.

**`ball` needs no scaling of its own.** It is `wide(orbit - (radius + EYE))`,
and `wide` is the angular size `ACROSS` at a distance, so a moon further off
is drawn bigger by exactly as much. The moon is the same size in the sky of
every world, which is the whole point of writing it as an angle.

**And a ride goes where the moon is**, per spec 0138, so `rides_at` is a
function now rather than a constant. `./orbit` with no distance rides the
moon's own ring on whatever world it is given.

## Acceptance criteria

- The moon orbits outside the
  air. — `moon::tests::the_moon_orbits_outside_the_air`
- And it is the width across the sky it was asked
  for. — `moon::tests::the_moon_over_the_garden_is_the_size_it_was`
- And the far plane still reaches
  it. — `moon::tests::the_far_plane_reaches_the_moon`

### Verified by hand

- **`--radius 213451`**, where the moon used to ride inside the troposphere.

## Out of scope

**The star box.** It is sized off the air and the moon together through
`garden::sky_far`, which takes the larger of the two, so it follows them both
and needs nothing of its own.

**How long a lap takes.** A moon's rate is a day a lap because a moon should
take a night to cross the sky, and that is an angle rather than a distance.
