# 0347 A storm that is piled up

**Status:** implemented
**Date:** 2026-12-24

## Goal

Jake, having walked out to the stone under a storm: *we have lightning,
kind of, and thunder. but no storm clouds.* Make a storm look like one.

## Behavior

The storm was a flat grey wash from the horizon to over your head, with no
cloud in it anywhere, and the reason is that a sky here is one number.
Spec 0099 put the weather on a single axis, how much cover there is, and
placed the four named skies along it: clear at nought, fair at 0.60, storm
at 0.88, overcast at 1.5. Everything the sky looks like is read off that
axis, so a storm was drawn as very nearly an overcast and an overcast is a
lid.

What tells a thunderhead from a sheet is not how much of the sky it fills.
It is that the air has gone up instead of along. So a sky has a second
number, `Weather::piles`, read between the named skies the way their
colours are, and the storm is the only one with any. A day that rolls a
cover between fair and storm piles up as it goes.

Everything the body of air is drawn with leans on it:

| | a sheet | a storm |
| --- | --- | --- |
| floor | 220 m | 150 m |
| depth | 420 m | 1,100 m |
| field laid at | 1,100 m a turn | 3,400 m |
| cover | 0.84 at the storm's own | 0.62 |
| weight | 0.035 at the storm's own | 0.45 |
| band | up over 0.18, thinning over 0.42 | 0.05 and 0.18 |

The field's own width did most of the work. A thunderhead is one cell
miles across and the field was laid at eleven hundred metres a turn, so
the first piled-up storm came back as mottling: the right amount of cloud
in pieces the size of a fair day's.

The cover and the weight go opposite ways, which is the trade the old
numbers could not make: fewer clouds, and weight in the ones there are.
Cut back to 0.62 there are breaks to see the tower against, and at 0.45 a
ray that goes into one does not come out the other side.

Engine spec 0162 is what lets the band be asked for, and engine spec 0163
is what keeps the deeper, wider march from costing more than the sheet it
replaced.

A sky with nothing piled up in it is drawn exactly as it was: every number
above is the old one at `piles` of nought, and the fair sky's picture is
unchanged to the pixel.

## Acceptance criteria

- The storm is the one sky with air piled up in it. —
  `sky::tests::only_the_storm_piles_the_air`
- A day turning toward a storm piles up as it goes, and an overcast on the
  far side of it does not. —
  `sky::tests::the_air_piles_up_as_a_day_turns_toward_the_storm`
- A storm stands in a lower, deeper band, laid wider, cut back and heavier
  where it survives the cut. —
  `sky::tests::a_storm_stands_in_a_deeper_band_than_a_sheet`
- A sky with nothing piled up in it reads every number the old way. —
  `sky::tests::a_fair_day_is_drawn_as_it_always_was`

### Verified by hand

- The storm is a tower over the village rather than a grey wash. —
  `./target/release/xanadu --go stone --at 0.3 --day 3600 --sky storm
  --record`, and look up.
- The fair sky has not moved. — the gate's own pictures, which draw it
  from the garden, the field and the village and pass unchanged.

## Out of scope

The bolt, which is the other half of what Jake asked for and is its own
piece of work. The storm's own light on the ground, which is still a fair
day's: what is overhead got darker and what you stand on did not.
