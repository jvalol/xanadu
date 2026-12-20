# 0322 The baths sound like tile

**Status:** implemented
**Date:** 2026-12-19

## Goal

Jake: *now the tile.* The third of the three sets that came out of one
pack of indoor steps, after the carpet of spec 0321 and the `stone` set
that was deleted before either.

## What was wrong with them

The same thing as the carpet, from the other side. The old four
measured 948 to 1554 Hz at the centroid with 71 to 89 per cent of the
energy under 1.5 kHz; the boards are 741 to 1504 and 70 to 90. The two
hard floors in the building were the same measurement, so walking out
of the cellar into the baths told you nothing.

They were picked for sounding reverberant, which is the right instinct
and the wrong place to apply it: a recording made on a floor in a room
carries that room, and one picked for ringing off a pack recorded
somewhere else carries whatever that somewhere was.

## Where they came from

[Footsteps on tiled bathroom](https://freesound.org/s/260782/) by
brandonb1111 on Freesound, CC0, which is a recording made in the room
the sound is named after. Freesound's preview mp3, for the usual
reason.

Nine steps in eighty-seven seconds and six have room for a 0.32 second
cut. Four of those six, picked for spread.

## What it measures

| Floor | Centroid | Under 1.5 kHz |
| --- | --- | --- |
| `carpet` | 668 to 1239 Hz | 86 to 91% |
| `boards` | 741 to 1504 Hz | 70 to 90% |
| **`tile`** | **1473 to 1961 Hz** | **53 to 69%** |
| `stone` | 1711 to 2393 Hz | 74 to 78% |
| `grass` | 2697 to 3931 Hz | 54 to 72% |
| `gravel` | 3633 to 4774 Hz | 12 to 19% |

Brighter than the boards and with a third less of the step down low,
which is what a hard glazed floor is. It overlaps the stone at the
centroid and parts from it on the second column: the bridge's slab
keeps three quarters of its energy under 1.5 kHz and this keeps about
three fifths, so the stone is the heavier of the two hard floors and
the tile the sharper. That is the right way round for a six metre
masonry deck against a bathroom floor.

The room is in them. Each step falls to a tenth in 10 to 70 ms, which
is the bathroom ringing and not anything done here.

## The three that lost

**Sneakers on tile, slow pace**: 1639 to 2929 Hz, falling in 4 to 8 ms.
Dry. A tiled floor in a room with soft furnishings in it, which is a
bathroom floor in a bedroom.

**Soft soled shoes on tile**: 1766 to 4308 Hz, with one of the six up
in the gravel's band.

**A marble hall**: 698 to 879 Hz with 88 to 94 per cent under 1.5 kHz,
duller than the carpet of spec 0321. The same trap as the muffled
carpet that spec refused: the title says the surface and the
measurement says the recording.

## Acceptance criteria

- The baths still sound like tile and the rooms beside them still sound
  like what they are. — `noise::tests::each_room_sounds_like_its_own_floor`
- No two floors share a recording. —
  `noise::tests::no_two_floors_sound_the_same`
- Every one of its files reads as a step and is inside the cap the
  walking pace sets. — `noise::tests::every_floor_has_footsteps_that_read`
- None of them begins or ends on a click. —
  `noise::tests::nothing_begins_or_ends_with_a_click`
- Tile is still the loud floor. —
  `noise::tests::carpet_is_the_quiet_floor_and_tile_the_loud_one`

### Verified by hand

- Walk the cellar, through the well and into the baths, which is boards
  to tile in a few seconds and the comparison this was failing. —
  `./stand --go baths`
- And stand in the pool, where the water takes the tile's place.

## Out of scope

**The loudness**, 0.58 and unchanged, for the reason spec 0321 gives
about the carpet's.

**The water**, which is the other thing underfoot in that room and came
from a recordist who was standing in some.
