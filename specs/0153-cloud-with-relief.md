# 0153 Cloud with relief

**Status:** implemented
**Date:** 2026-12-02

## Goal

A cloud has shape on it rather than being a flat hole in a shell.

## Why there is anything to fix

A deck is one surface with a cut-out in it, so however deep the field runs
under a cloud the cloud is flat. From under it, a ceiling with a pattern.
Jake: *clouds should grow and shrink, they should have thickness. cumulous
clouds should look fluffy for instance.*

**A stack of slices was the first answer and the wrong one.** Each slice the
same field cut a little deeper and hung a little higher, so a cloud is a
mound: five of them for the cumulus deck, two each for the sheet and the
wisps. From above it reads as a mound. From underneath, which is where anybody
stands, you see the slices edge-on and it reads as a stack of plates. It also
took the frame's work from 7.5 ms to 9.46 against a budget of 8.33, with the
95th at 12.47. Reverted whole.

Thickness from below is a shading problem and not a geometry one. The field
the cloud is cut from has a slope, and a slope is a surface.

## Behavior

**`sky::shell_bumps` draws a deck's relief off its own field's gradient**,
through `shell_deep`, which is the same reading `shell_cover` cuts the cloud
from. One place, because a relief off a second copy of the field lights a
cloud that is not where the cloud is.

**And the same span, read where the field is.** The system field spec 0140
puts the weather in is the sky's own, so the range it is stretched against is
taken there as well, in both bakes. `shell_bumps` took it at the sky while
`shell_deep` sampled a shell's half seed, which is the range of a field
nothing in the picture sampled: at the cumulus deck's standing half the worst
normal was out by 42 of 255. Both are spans of the same kind of value noise
so they sit within a fiftieth of each other, which is why nothing showed it.
Spec 0140 then put the sample at the sky to match, so there is one field and
one span of it.

**Half the cover's own size**, because what it carries is the field's slope
and the slope of a thing is smoother than the thing.

**One picture a half, and the sun does the rest**, per the engine's spec 0124.
No geometry, no extra fill, and the frame's work went from 7.5 ms to 4.03 with
the 95th at 4.43: the measurement that matters is that this is cheaper than
what it replaces rather than dearer.

**`BUMPS` is 16 and not 42.** At 42 the steepest edges of the field came out
as hard dark gashes, which is a crease and not a cloud.

**`faced_at` says which picture a deck's half uses**, in the order `DECKS` and
`HALVES` put them, because a game building the list and a game reading it are
two places and an index is exactly the thing that comes apart between them.

## Acceptance criteria

- The decks are three skies and not one, which the relief reads the same field
  as. — `sky::tests::no_two_kinds_of_cloud_are_one_sky`
- An overcast world is not a closed
  one. — `garden::tests::an_overcast_world_is_not_a_closed_one`
- The relief reads the weather the cover is cut
  from. — `sky::tests::the_relief_and_the_cover_read_one_weather`

### Verified by hand

- **A fair sky from seventy metres**, which was flat and now has lobes and
  shading across it.

## Out of scope

**Growing and shrinking.** The weather's cover already grows and shrinks the
whole sky together, and spec 0143's `lags` staggers the decks against each
other. What neither does is let one cloud bloom while its neighbour fades,
which wants the field itself to move and is not this.

**A cloud seen edge-on.** Relief is shading, so a deck is still one surface:
flown through, it has no inside.
