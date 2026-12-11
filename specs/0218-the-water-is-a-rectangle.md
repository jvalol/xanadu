# 0218 — The water is a rectangle and the tub is not

**Status:** implemented
**Date:** 2026-12-09

## Goal

Hold the tub's water inside the tub's turned wall.

## Why there is anything to fix

Jake, 2026-12-09, off a clip he made: *the water seems to not be clipped
by the tub's walls.*

The engine's `Water` is a box. Its size is a `Vec2`, its `holds` is two
comparisons, and its mesh is a rectangular grid with a skirt hung off the
rim. Spec 0206 turned the tub's corners at a radius of 4.2 and nothing
told the water, so each of the four corners of an eighteen metre square
stood **1.74 m** past the wall, with the skirt and the whole depth of the
body hanging out in the room. Measured, not estimated: the test's control
reads 1.740.

**Four specs guarded the crust and none guarded the water.** The crust has
had `no_foam_hangs_over_the_tub` since spec 0206 and the thing it floats
on had nothing at all. The same shape of miss as spec 0212, where every
guard that claimed to keep foam in the tub had only ever asked it of the
spheres.

## Behavior

`spa::hold_water_in_the_tub` walks the finished mesh and pulls any vertex
nearer the wall than `TUB_WATER_IN` back to it. `inside_tub` is an exact
signed distance to the turned wall, so a vertex outside walks in along its
gradient and lands on the wall in one step.

**A pull and not a cut.** Dropping the triangles that fall outside leaves
the water ending on the grid rather than on the wall, in steps of 12 cm,
and changes how many indices the mesh has, which costs the engine a new
range every frame. Moving vertices keeps the mesh exactly the size it was.

Every vertex and not only the sheet's, because the skirt's nodes stand at
the same places and would otherwise be left hanging where the corners
used to be.

## Acceptance criteria

- no vertex of the drawn water stands outside the tub's turned wall — `spa::tests::no_water_hangs_over_the_tub`
- and holding it in does not change how many vertices it has — `spa::tests::no_water_hangs_over_the_tub`
- the engine's own water does hang out, so the test is asking something — `spa::tests::no_water_hangs_over_the_tub`

## Out of scope

- The engine's `Water`, which stays a box. A shape there would serve one
  caller and the arcade has three water bodies, two of them rectangular
  on purpose.
- The corner cells' normals, which are stretched a little by the pull.
  The water's normal is mostly the wave field's rather than the grid's.
