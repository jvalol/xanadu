# 0179 The sky is measured on the world it was written on

**Status:** implemented
**Date:** 2026-12-05

## Goal

Every length in the sky reads the same ruler, so changing how big the world
is changes how big the world is and nothing else.

## Why there is anything to fix

Spec 0145's `--radius` and spec 0136's lap are two questions with one
answer until somebody moves one. On 2026-12-04 the lap went from two
kilometres to twenty, and `world::WRITTEN_ON` was split off `world::AROUND`
that day for exactly this: `scaled` asks which world the sky's heights and
the land's relief were measured against, and it had been reading the
default lap.

`scaled` was converted and three other sites were not. Each wrote
`AROUND / TAU` where it meant the ruler, and each had been right while the
two were one number.

Jake, told that one of them might be deliberate: *if that was deliberate,
it was not by me. units should be consistent.*

| Where | What it pairs with | What it read |
| --- | --- | --- |
| `sky::deck_cells` | `deck.up`, metres on the written world | the lap |
| `sky::thick` | a column whose height is `scaled` of a written one | the lap |
| `field`'s wall standoff test | `scaled(1.0)`, a ratio against the ruler | the lap |

`world::written_radius` is the fourth name for it and the only one now.

## What the air was doing

The column's height scales with the radius and `DENSEST` is per metre, so
the depth through it is the one times the other and the scale has to
cancel. Dividing by the lap, it cancelled only while the lap was the ruler:

| lap | depth through the column |
| --- | --- |
| 2 km | 3.24 |
| 20 km | 32.42 |
| 40 km | 64.85 |

Thirty-two is what spec 0174 tuned on 2026-12-05, by eye, on the twenty
kilometre world. So the picture today was right and would have stopped
being right the next time the lap moved. It is 32.42 at every lap and every
`--radius` now.

**`DENSEST` is 0.193 where it was 0.0193, and it is the same air.** The
constant's unit changed from per metre on the default world to per metre on
the written one, which is a factor of ten in the name and none in the
frame. Spec 0174's own measurements stand.

## What the decks were doing

`deck_cells` is a ratio of two angles and not a scale, so this one is not a
constant factor. At `CLOUDS_READ_AT`, which is 60 and where spec 0173's
`CLOUDS_FINER` was tuned, it barely moves. The decks either side of it do:

| deck | up | was | is |
| --- | --- | --- | --- |
| stratus | 30 | 5.94 | 5.52 |
| cumulus | 55 | 3.27 | 3.23 |
| cirrus | 100 | 1.82 | 1.99 |

Which is why `CLOUDS_FINER` went in forty minutes after the lap moved and
still reads right: it was tuned at the one height this was not wrong at.

## What moved

Fifteen round references, all outdoors under cloud. Nothing on the flat
world moved, no deck being drawn there, and nothing indoors.

| | moved | | moved |
| --- | --- | --- | --- |
| sky-overcast | 24.8% | moon-behind-cloud | 3.0% |
| sky-storm | 16.3% | horizon | 2.4% |
| sky-fair | 12.5% | village-common | 1.8% |
| steading | 10.0% | field | 1.7% |
| bridge | 5.2% | village | 0.7% |
| village-cook | 4.0% | garden | 0.7% |
| pond | 3.5% | village-well | 0.4% |
| village-horses | 3.2% | | |

## A fourth site, found on 2026-12-06

`sky::air_at` is the readout `--where` prints: which layer of the air you
are standing in. It compared `world::over_the_ground`, metres on this
world, against `Layer::top`, metres on the written one, and said "space"
from 168 metres up whatever the radius. On the default ball the air
actually goes to 1680, and on the 213 km world to 112,656.

**The sweep that found the other three could not have found this one.**
Each of those spelled `AROUND / TAU` and the search was for that spelling.
This one has no constant in it at all: it is a comparison between two
numbers in different units, and nothing about either one's type says so.
The only way to it is to ask of every written length what it is being
measured against.

What it cost is a diagnosis. The descent from orbit that found spec 0138's
black clouds was read off this line, and the handover it placed at "100
written metres" was placed with a readout that had been calling the whole
descent space. The step in the frame was measured off renders and stands.
Where it sits was found again on 2026-12-06 and is not where that line put
it: the stratus deck's own height and not the cirrus deck's, which does not
step at all. Spec 0180 holds the numbers.

## Acceptance criteria

- The air's column is as deep as spec 0174 tuned it, whatever the radius.
  — `sky::tests::the_air_is_as_deep_as_it_was_tuned`
- A deck's noise is the same number asked in written metres against the
  written radius and in this world's metres against this world's radius,
  which is what `deck_cells` claims to be doing. —
  `sky::tests::a_deck_s_noise_is_the_same_reached_the_long_way`
- A piece of the field's wall stood the same off the arc on any world.
  Spec 0274 took that wall, and with it the only thing in this building
  that was cut to a length the world decided.
- The readout names the layer you are in on this world, at five heights
  where the two rulers disagree about the
  answer. — `sky::tests::the_air_s_readout_names_the_layer_on_this_world`

Both of the new ones were run against the old arithmetic and fail: the
column comes to 324.24 where it was tuned at 32.42, and the stratus deck
reads 5.9445 cells one way and 5.5242 the other.

### Verified by hand

- The two worst frames, `sky-overcast` at 24.8 per cent and `sky-storm` at
  16.3, looked at against their old references. The wisps are a little
  softer and neither reads as different weather.

## Out of scope

**`main::stretches_to`.** It is the fourth site spelling `AROUND / TAU` and
it is the one that means the lap: it pairs the number with `EYE`, which is
a body's height in real metres and not a written one, and what it wants is
that the default world is the one that is not stretched.

**Which of the two constants should survive.** Jake: *two ways of
describing a system is more of an academic thing to compare. here there
doesn't need to be divergence, at least not yet.* They diverge today
because the lap moved and the sky's numbers did not. Folding them back
together means rescaling every written length once, which is a separate
piece of work and a separate decision.
