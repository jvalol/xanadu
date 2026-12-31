# 0394 A cape as deep as the body, once

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on a clip of the steading: *pieces of the figure move through each
other. they should flow naturally with each other.*

Hunting that turned up a fault of my own from spec 0391, two commits
back. It is not the whole of what he filmed and the spec says so at the
end.

## Behavior

### The body's depth went on twice

A figure's torso is `TORSO_DEEP` as deep as it is wide, and the draw has
always squashed the whole garment by that when it puts it on: a round
lathe in mesh space comes out the body's shape on the body. Spec 0391
read `cloak_cloth` on its own, found a circle, and put a second
`TORSO_DEEP` inside it. So the cape anybody saw was **0.49 as deep as it
was wide against a torso at 0.70** — a third shallower than the chest it
hangs on.

Measuring the mesh is what hid it, and the test that was meant to hold
this measured the mesh too. It now asks `worn_as`, which is the garment
as it is worn and the only shape there is.

**And its bar was a quarter either way**, two fold depths, which admits
0.49 against 0.70 without noticing. Put back as a control, the old test
passed. Measured, the section comes out 0.7005 to 0.7001 the whole way
down, so the bar is a hundredth now.

### `worn_as` is one place

The scale was written out beside the push in `main` and half of it was
written again inside `cloak_cloth`. A garment and the chest under it
have to agree about how deep a person is, and that is one number. It is
`people::worn_as` and both call it.

### And the wool is one thickness

Spec 0391's other half goes with it. The thickness is laid along the
section's radius again, which is the simple form, but divided by that
radius: a superellipse runs five percent over one at the corners, so
without it the wool is that much thicker at the shoulders than at the
back. The test that holds this is down from a twentieth to a hundredth
of a millimetre.

## Acceptance criteria

- The cape is as deep as the body under it **once it is worn**, to a
  hundredth. —
  `people::tests::the_cloak_hangs_on_a_section_as_deep_as_the_body_under_it`
- The wool is one thickness all the way round. —
  `people::tests::the_cloth_has_two_sides`
- And the figure anybody walks up to still matches its picture. —
  `tests::the_einherjar_is_drawn_close`

### Verified by hand

- Three negative controls: the squash put back inside the mesh, the
  offset laid along the radius untouched, and a `worn_as` that does not
  squash at all. The first of those is the fault this spec fixes, and
  the old test passed it.

## Out of scope

**What Jake actually filmed, which is still there.** At a stride the
hand swings 0.15 behind the middle and comes out through the back of the
cape by 52 millimetres, on the stoutest build, at the wrist. Standing
still nothing pokes out at all: measured over 200 builds and the whole
walk, the worst at rest is nought.

The depth going on twice made that worse and fixing it does not fix it,
because the cape is long enough now to cover the arms and spec 0392's
clearance tests all ask about an arm hanging at rest — `arm_at` says so
in its own first line. The cloth has to lie over a limb that moves, which
is the next spec and is the thing he asked for: *they should flow
naturally with each other.*
