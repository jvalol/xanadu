# 0321 The hall sounds like carpet

**Status:** implemented
**Date:** 2026-12-19

## Goal

Jake: *now do the carpet.* `res/steps/README.md` has carried the line
since the footsteps were first recorded: **carpet is the weakest match,
a hard-floor recording picked for being the dullest of what was
available, and the hall is the most walked floor in the building.**

## What was actually wrong with them

Not that they were bright. That they were four different surfaces.
Measured on the loudest 1024 samples, the old four ran 880 to 2220 Hz
at the centroid with 54 to 91 per cent of the energy under 1.5 kHz,
which is a spread wider than the gap between boards and gravel. One of
them had a 66 ms rise, which is not a footfall arriving.

The new four run 668 to 1239 Hz and 86 to 91 per cent, with rises of 2
to 4 ms.

## Where they came from

[light footsteps on carpet walk.flac](https://freesound.org/s/545540/)
by rsellick on Freesound, CC0. Freesound's preview mp3, for the reason
the water, the grass and the stone are: the original needs an account.

Twenty-one steps in it and six have room for a 0.32 second cut without
the next one arriving. Four of those six, picked for spread rather than
for being the dullest.

## What the measurement can and cannot say

| Floor | Centroid | Under 1.5 kHz |
| --- | --- | --- |
| **`carpet`** | **668 to 1239 Hz** | **86 to 91%** |
| `boards` | 741 to 1504 Hz | 70 to 90% |
| `tile` | 948 to 1554 Hz | 71 to 89% |
| `stone` | 1711 to 2393 Hz | 74 to 78% |

Carpet does not separate from the other indoor floors and should not.
It sits at the dull end of the same band: every file is above 86 per
cent where the hard floors fall to 70, and its brightest is duller than
the brightest of either. A shift, not a gap, which is what carpet over
boards in one building is.

**And the set that measured furthest away is not the one here.**
[Muffled Steps On Carpet](https://freesound.org/s/353264/) came out at
239 to 464 Hz with 91 to 97 per cent under 1.5 kHz, below everything
else in the building by a long way, and it is wrong. Its crest factor,
the peak over the file's RMS, is 2.3. There is no strike in it. That is
what walking heard through a ceiling sounds like, not what walking
sounds like: every other footstep in here is 5 to 15 and the four
chosen are 9.8 to 15.1.

Written down because the obvious reading of spec 0318's measurement is
that further from the other floors is better, and it is not. The
measurement catches one fault, a texture standing in for a footfall,
and the crest factor is the second way of catching the same thing.

## Acceptance criteria

- The hall still sounds like carpet and the rooms beside it still sound
  like what they are. — `noise::tests::each_room_sounds_like_its_own_floor`
- No two floors share a recording. —
  `noise::tests::no_two_floors_sound_the_same`
- Every one of its files reads as a step and is inside the cap the
  walking pace sets. — `noise::tests::every_floor_has_footsteps_that_read`
- None of them begins or ends on a click. —
  `noise::tests::nothing_begins_or_ends_with_a_click`
- Carpet is still the quiet floor. —
  `noise::tests::carpet_is_the_quiet_floor_and_tile_the_loud_one`

### Verified by hand

- Walk the hall, then through to the nook and down the stair, which is
  carpet to boards in six seconds. — `./stand`

## Out of scope

**The loudness.** 0.34 and unchanged: it is a decision about how loud
the hall is against the other rooms, not a property of the recording,
and nothing about this set argues with it.

**A test on the measurement**, for the reason spec 0320 gives. The
numbers are in the spec and the suite holds the things that are not
judgement.
