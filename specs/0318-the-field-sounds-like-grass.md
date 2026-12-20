# 0318 The field sounds like grass

**Status:** implemented
**Date:** 2026-12-19

## Goal

Give the field a floor of its own. It had been walking on the garden's
raked gravel since spec 0040, which said so in writing and called it a
hole rather than a decision.

## Why there is anything to fix

Jake, 2026-12-19, standing at the bridge's foot: *the footsteps sounds
like gravel. it's a rainbow bridge, not a construction site.* And after
spec 0317 put him back on the field rather than in the baths: *now make
the field sound like grass.*

The field is the one surface outside, it is the first thing anybody
walks on leaving the building, and it runs to the horizon. Of all the
floors here it is the worst one to borrow.

## Behavior

`Underfoot::Grass`, with four recordings, under `Room::Field` alone. The
garden keeps its gravel, which it is actually made of.

Loudness 0.38, quieter than every floor but the carpet, because grass
gives under a foot where every other floor here holds it.

`can_run`, `pace` and `longest` take it on their defaults, which is
right: you run on grass, you cross it at walking pace, and a step on it
is as short as a step anywhere that is not the pool.

## Where the recordings came from

OwlStorm's [Footsteps pack](https://freesound.org/people/OwlStorm/packs/9344/)
on Freesound, CC0, `Grassy Footstep 1`–`4`. One recordist, one surface,
one afternoon in 2012, already cut to single steps. Four is what a floor
here takes; `res/steps/README.md` holds the pipeline they went through
and the measurement.

## Two that did not get this far

**Synthesised.** A contact click and three inharmonic partials at 497,
538, 571 and 619 Hz, which measured defensibly and which Jake heard in
ten seconds: *no, the footsteps sounds became far worse.* That is what
`res/steps/README.md` opens by saying, and writing one anyway is how the
line got there twice.

**A glass recording**, downloaded, cut to five clean steps and measured
at 3290 to 11000 Hz with 1 to 34 per cent of its energy under 1.5 kHz.
Never put in the tree. Both of those were textures with a pitch rather
than footfalls, which is the one thing the measurement is good for
catching.

## Acceptance criteria

- The field sounds like grass and the garden beside it still sounds like
  gravel. — `noise::tests::each_room_sounds_like_its_own_floor`
- No two floors share a recording. —
  `noise::tests::no_two_floors_sound_the_same`
- Every one of its files reads as a step and is inside the cap the
  walking pace sets. — `noise::tests::every_floor_has_footsteps_that_read`
- None of them begins or ends on a click. —
  `noise::tests::nothing_begins_or_ends_with_a_click`
- Carpet is still the quiet floor with grass beside it. —
  `noise::tests::carpet_is_the_quiet_floor_and_tile_the_loud_one`

### Verified by hand

- Walk out of the garden and west to the runestone. — `./stand --go stone`

## Out of scope

**The landing at the top of the bridge**, which answers field and so now
walks on grass two and a half thousand metres up. It was gravel before
this and wrong in the same way. Valhalla's floor is its own question.

**Carpet**, which `res/steps/README.md` has called the weakest match
since it was written: a hard-floor recording standing in for the most
walked floor in the building.
