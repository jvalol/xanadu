# 0345 The bed of the crossing

**Status:** implemented
**Date:** 2026-12-23

Elysium's crossing is a third of a metre deep and you can see through it, and
until now there was nothing under it to see. The bed was one matte box the
colour of dry sand, 150 metres by 35, so standing in the water and looking
straight down gave a grey wash with the sky's own reflection over it: no
bottom, no scale, and no way to tell shin-deep water from a painted floor.
It is the third fault spec 0133 wrote down, and the last of them.

Three things make a bottom read as a bottom: a picture with the ripples the
current leaves in it, stones lying in it, and a tone that is wet sand rather
than mud.

## Goal

Make the bottom of the crossing visible through the water it is under.

## What it does

**The bed wears a picture.** `bed_face` is a tiling texture of wet sand, laid
on each cut piece of the bed the way the shores wear `sand`. Its tile is three
metres, closer than the beach's four, because the bed is looked at from a
metre up and the beach is walked along and read at ten.

**Its ripples stand across the current.** Ridges in a bed stand square to the
water going over them, and this water runs the length of the crossing, so the
picture repeats along the crossing's long axis and the crests run the way you
wade. The crests wander along their own length and a second, shallower set
crosses them, because one wave however bent is still one wave and reads as
corduroy.

**Stones lie in it.** A lattice round the eye, two metres apart, holds stones
of nine to forty-six centimetres, two thirds buried and flatter than they are
wide. They are drawn within forty metres and not beyond: past that the surface
gives back the sky rather than what is under it, per the engine's spec 0159,
so a stone out there is under a mirror.

**And it is sand, not mud.** `aim::BED_SAND` sits between the dry beach and
`WET_SAND`, which is the strip the water has just left. Tinted at the
waterline's own number, under water that takes a third of the light out again,
the crossing read as a mud floor between two pale banks.

## Acceptance criteria

- Every stone lies inside the bed and within the distance it is drawn to, is
  one of the three cuts, and is flatter than it is wide —
  `elysium::tests::every_stone_is_in_the_bed_and_within_reach_of_the_eye`.
- A stone belongs to its cell, so walking past and back finds the same stones
  where they were — `elysium::tests::the_stones_stay_where_they_were_when_you_walk_past`.
- The bed's picture is sand's own tone and is not one tone —
  `elysium::tests::the_bed_s_picture_is_sand_with_something_in_it`.
- Its ripples repeat across the current and not along it —
  `elysium::tests::the_bed_s_ripples_stand_across_the_current`.
- The bed box drops the same hair the shores do, so the picture laid on its
  top is not two exposed faces in one plane — verified by hand.
- Standing in the crossing and looking down shows the bottom through the water
  — verified by hand.

## Out of scope

**Light bent by the surface onto the bed.** The bright wobbling net a real
shallow crossing throws on its bottom comes from the surface focusing the sun,
and the bed knows nothing about the water over it. It is the next thing this
would want and it is an engine question, not this building's.
