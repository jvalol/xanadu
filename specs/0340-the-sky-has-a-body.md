# 0340 The sky has a body

**Status:** implemented
**Date:** 2026-12-23

## Goal

The weather is a body of air the eye looks into, not three turning shells
with cloud painted on them. The painted sky stays, behind `--painted`.

## Why

Jake, watching the painted cloud from the garden: *the clouds are reading
as just rotating shells, they should merge and blend with each other. they
should have depth.* Then, of what to do about it: *lets do the engine
pass. we can address what it costs later, i want the honest answer to
clouds.*

Engine spec 0155 is that pass. This is what the building hands it.

## Behavior

**One shell of air, between [`sky::BODY_FLOOR`] and that plus
[`sky::BODY_THICK`] over the ground.** Every kind of cloud lives in it at
once, because what makes cloud flat or heaped or wispy is where in the
shell it stands, which is the shape of the field rather than three
separate layers.

**The field is baked once and read at [`sky::shape_spans()`] metres a
turn.** It is the same volume Valhalla's gold reads, since a shader binds
the textures it was built with.

**How full the sky is caps short of one.** [`sky::COVER_MOST`] is 0.86,
because coverage is a threshold on the field and a full sky is a lid with
nothing in it to look at.

**And how heavy the air is falls as the sky fills**, from
[`sky::BODY_DENSE`] at a fair sky to [`sky::BODY_SHUT_DENSE`] at the
fullest one. This reads backwards and is not: held at a fair sky's weight,
an overcast came out opaque within the first few steps of every ray, so
the whole sky was one flat grey wall and the blessing comparison showed it
as exactly that.

**The weather blows at [`sky::A_SECOND`] metres a second**, whatever the
day's length. Written in the wrong unit twice: as 1.4 metres a second
nothing moved at all, and Jake read it off a clip, *they don't move, they
just fade into nothing*; as spans of the field a day it moved, and then
`--day 600` divided it by thirty and the sky stood still again. The day's
length is a dial for staging the sun, not a time-lapse rate for the whole
world. Spec 0422 found the third wrong unit: sixty metres a second, picked
off the horizon, is eight degrees a second overhead.

**`--painted` brings the old sky back whole.** Three shells with cloud on
them, their own drift, their own glory. Jake: *I like the old version,
keep it as an option. it has its merits so lets not lose that work.*

## Acceptance criteria

- The painted shells are only drawn when they are asked
  for. — `sky::tests::the_painted_decks_are_drawn_only_when_asked_for`
- A fuller sky is not a heavier
  one. — `sky::tests::a_shut_sky_is_lighter_than_a_fair_one`
- No sky is a
  lid. — `sky::tests::no_sky_is_full`
- The weather blows at one speed whatever the day's
  length. — `sky::tests::the_weather_blows_at_the_same_speed_whatever_the_day`
- And starts where the field was
  baked. — `sky::tests::a_still_sky_has_not_blown_anywhere`

### Verified by hand

- **The three skies, looking up.** fair, overcast and storm each have
  shape and show where the sun is. Before the weight was made to fall,
  overcast and storm were flat grey walls.
- **The drift, over six moments of a day.** Features translate and
  persist, both pinned to `--sky fair` and unpinned.

## Out of scope

**Cloud shadow on the ground.** Engine spec 0155's "not yet" is still not
yet.
