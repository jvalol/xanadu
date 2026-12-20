# 0320 The bridge has a stone set of its own

**Status:** implemented
**Date:** 2026-12-19

## Goal

Jake: *now make the bridge stone a real stone set.*

Spec 0319 gave the deck and the landing `Underfoot::Tile` and said in
writing that it was standing in: the hard floor this building happened to
own, borrowed for a slab in the open. A bathhouse rings and a bridge two
and a half thousand metres up in the air does not, which is the whole of
what was wrong with it.

So `Underfoot::Stone`, four recordings, the seventh floor in the
building and the second one out of doors.

## Not the set that was taken out

There was a `stone` set before any of this and `res/steps/README.md`
says why it is gone: it was the cellar's floor and the stair's treads,
and indoors it came out as walking on pebbles in a room with a wooden
floor. Those are `Boards` now and should stay that way. This is the
surface that set was never asked about, which is a flat slab with
nothing over it.

## Where they came from

[footsteps shoes walk hard floor stone patio
nice.flac](https://freesound.org/s/637555/) by kyles on Freesound, CC0,
which is a recording of somebody walking across a stone patio out of
doors. Freesound's preview mp3 again, for the reason the water and the
grass are: the original needs an account. The pipeline converts
everything to mono 44.1 kHz anyway.

Eight steps are in the recording and four are here. The last was a
stride and a half behind the one before it and reads as an arrival
rather than a step; one of the remaining three was dropped for sitting
inside the tile's own measurement, below.

## The measurement

On the loudest 1024 samples of each file, against every other floor in
the building, the same script the grass was measured on:

| Floor | Centroid | Under 1.5 kHz |
| --- | --- | --- |
| `boards` | 741 to 1504 Hz | 70 to 90% |
| `tile` | 948 to 1554 Hz | 71 to 89% |
| `carpet` | 880 to 2220 Hz | 54 to 91% |
| **`stone`** | **1711 to 2393 Hz** | **74 to 78%** |
| `grass` | 2697 to 3931 Hz | 54 to 72% |
| `gravel` | 3633 to 4774 Hz | 12 to 19% |

It is a hard floor by the share of its energy down low, which is the
column it shares with the indoor floors, and it is brighter at the
centroid than any of them. The lowest stone file is above the highest
tile file, so nothing in the set overlaps the floor it is replacing.
**That is the measurement and not the judgement**, the same as it was
for the grass: all it can catch is a texture with a pitch where a
footfall should be.

The two sets that lost to this one were measured the same way and both
sat inside the indoor floors' band: [Footsteps - Stone, Rock, Concrete,
Cement](https://freesound.org/s/813622/) at 838 to 2670 Hz with five of
its six files under 1272, and [Footsteps on Old Concrete
Slabs](https://freesound.org/s/868548/) at 669 to 1505 Hz. Both are
indoor-sounding recordings of outdoor surfaces, which is the fault the
removed `stone` set had.

## How loud

0.55. Under the tile, which stays the loud one, and over the boards.
The tile is in a vaulted room that gives a step back to you and the
bridge has nothing over it at all, so a slab in the open being the
loudest floor in the building would be the ringing again by another
route.

## Acceptance criteria

- The landing, its east lip and the last of the deck are stone at every
  stage, and the steading a stride west of the slab is not. —
  `noise::tests::the_top_of_the_bridge_is_stone_and_the_ground_beside_it_is_not`
- No two floors share a recording. —
  `noise::tests::no_two_floors_sound_the_same`
- Every one of its files reads as a step and is inside the cap the
  walking pace sets. — `noise::tests::every_floor_has_footsteps_that_read`
- None of them begins or ends on a click. —
  `noise::tests::nothing_begins_or_ends_with_a_click`
- Carpet is still the quiet floor and tile the loud one, with the stone
  between the boards and the tile. —
  `noise::tests::carpet_is_the_quiet_floor_and_tile_the_loud_one`

### Verified by hand

- Ride up and walk about on the landing. — `./stand --go bridge`
- Walk off the west end of the landing onto the steading, which is the
  one place in the building where stone and grass meet.

## Out of scope

**A test on the measurement.** The table above is in the spec and not in
the suite, which is what spec 0318 did and for the same reason: the
numbers catch one fault, a texture with a pitch standing in for a
footfall, and every recording that has reached the tree in two rounds
now has passed it. A test holding a centroid band would be a test of
which recording came to hand.

**The hall in Asgard**, which has no floor of its own and answers
whatever the field answers, and Asgard's own ground, which is grass and
reads as grass.
