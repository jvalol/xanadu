# 0152 A sky with no corners

**Status:** implemented
**Date:** 2026-12-02

## Goal

The backdrop covers every direction on a round world, with no hole in it.

## Why there is anything to fix

`sky::dome_mesh`'s rim traces the garden's own square rather than a circle
round it, for a reason its own comment gives: a round dome over a square garden
has to overhang the sides to reach the corners, and that overhang was once a
pale arc cutting across the sky. The square is given up as the dome rises, by
`ROUNDS_BY`, because carried to the apex it puts four creases up the sky.

What the square leaves at the rim is a fold, and a fold can turn a triangle
over. Seen from a hundred kilometres up over a world 213 kilometres in radius, one
of its corners was a black triangle through the sky. Jake: *there's a strange
dark triangle here.*

**Five things it is not**, each ruled out by switching it off and looking:
spec 0121's planet shadow, the ball of air, all six cloud shells, the horizon's
hills, and the star box, which `sky::starlit` does not even draw at that
height. With the backdrop itself off, the sky is black everywhere and no
distinct wedge remains, so it is a direction the dome does not cover. With the
backdrop's picture replaced by a flat white, the wedge is unchanged, so it is
the geometry and not the wash.

It is also not the far plane. `renderer::backdrop_scale` measures a mesh's
reach from its own origin over its box's corners and scales it inside
`BEHIND_IT_ALL`, and that comment records this exact bug being found and fixed
once already.

## Behavior

**Round all the way down when the world is round.** There is no square garden
rim to reach on a ball, so the square buys nothing there and costs a fold.
The flat world keeps it, with its own reason and its own tests.

## Acceptance criteria

- Nothing of the sky is inside the
  building. — held by nothing since spec 0195. The dome it was asked of is
  gone; the backdrop is a sphere the engine sizes to the far plane.
- You can see as far as the
  sky. — held by nothing since spec 0195.
  `moon::tests::the_far_plane_reaches_the_moon` and
  `moon::tests::the_camera_sees_past_the_star_box` are what ask it now.

### Verified by hand

- **`--radius 213451` from 106 kilometres up**, which is where the hole was.

## Out of scope

**The flat world's creases.** `ROUNDS_BY` still eases the square away as the
dome rises there, and the fold at its rim is still a fold. Nothing on that
world has ever been high enough to see through it.

**Why a fold turns a triangle over.** The hole is where the dome does not
cover a direction and the square is the only thing in that mesh that can fold,
which is enough to fix it and is short of a proof.
