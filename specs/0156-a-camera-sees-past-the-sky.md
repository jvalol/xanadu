# 0156 A camera sees past the sky

**Status:** implemented
**Date:** 2026-12-03

## Goal

The stars are there in every frame, rather than in some of them.

## Why there is anything to fix

`garden::sky_needs` said how far the camera has to see, and what it said was
the star box's own corner: `sky_reaches * STARS_OUT * 0.5 * sqrt(3)`, which is
the box's half extent through three. The box is drawn at that scale. So the far
plane stood exactly on the box's eight vertices, to the last digit a readout
can print: far 2040166.1 against a box corner of 2040166.1 on the moon's ring
at radius 213451.

A plane exactly on a vertex is a plane that rounding decides, and the box is
one shape, so what rounding decides is the whole sky. Riding that ring the eye
moves 2,668 m a frame and lands somewhere new on the f32 grid each time, which
is a fresh answer every frame. Counting bright pixels in a patch of sky away
from the planet, over twelve frames of Jake's own clip: **78, 132, 146, 0, 0,
0, 0, 0, 0, 0, 321, 337.** Jake: *the stars and sun and moon flash*.

**Measured, not chosen.** The same clip replayed with the camera's reach
multiplied by a clearance:

| clearance | bright pixels, six frames |
| --- | --- |
| 1.0 (as it was) | 78, 132, 146, 0, 0, 0 |
| 1.0001 | 122, 6521, 0, 6113, 0, 5406 |
| 1.001 | 7245, 6955, 6450, 6049, 6128, 0 |
| 1.05 | 7579, 6976, 6920, 6299, 6004, 6023 |
| 1.2 | 7522, 6898, 6929, 5951, 6125, 6072 |

A ten-thousandth of clearance is a coin toss, a thousandth is nearly always
there, a twentieth never fails. Nothing in between full and empty, which is the
mark of a shape dropped whole rather than trimmed at an edge.

**Three things it is not**, each ruled out by reading the same 3,402 frames
rather than by argument. The star box is never culled: `holds_sphere` kept it
on every frame. The gates never flicker: `garden::starlit` sat at 0.9935 all
run and both `showing` values at 1.0000. And it is not the sun's or the moon's
light drowning them, since the two runs above differ in the far plane alone,
carry the same hour and the same bodies in the same places, and light the
planet identically.

**The engine already does this for the backdrop.** `renderer::backdrop_scale`
measures a mesh's reach over its box's corners and puts it inside
`BEHIND_IT_ALL`, and spec 0152 records that comment naming this exact fault
found and fixed once before. The star box is pushed as ordinary geometry and
never got the same treatment.

## Behavior

**`garden::sky_corner` is how far the box's corner stands**, which is what
`sky_needs` used to be.

**`garden::sky_needs` is that, `SKY_CLEARS` past it.** A tenth, which is the
first round number past where the measurement settles and the share
`STARS_OUT` already uses one layer down for the same job.

The clearance is a share rather than a distance, because both numbers grow with
the world: a fixed gap would be everything at one size and nothing at another.

It is a number of its own rather than a factor folded into `STARS_OUT` or into
the drawing, because how big the box is and how far the camera sees are two
questions that only happened to have the same answer.

## Acceptance criteria

- The camera sees past the box's corner, from the ground, from the air and
  from the moon's ring. — `moon::tests::the_camera_sees_past_the_star_box`
- The moon stays inside the backdrop and inside the
  stars. — `moon::tests::the_far_plane_reaches_the_moon`

### Verified by hand

- The ride has a star field in every frame. Replay the clip that found it:
  `./orbit --seed 123124 --radius 213451`. Before this the sky was black in
  ten frames out of twelve.

## Out of scope

**Whether the sun and the moon flash as well.** Jake reported all three. Both
hang well inside the far plane, at 1.05 and about 0.3 of `sky_reaches` against
a camera reaching 1.9, so neither is near the plane this fixes, and nothing
measured here shows them coming and going. If they still do with the sky
steady, it is a separate fault and this spec says nothing about it.

**The world-space frustum at that distance**, which is the engine's spec 0128
out of scope and unchanged: the camera's position still carries its own 6.25 cm
step six hundred kilometres out.
