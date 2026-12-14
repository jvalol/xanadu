# 0292 The rails are light too

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake, looking up at the bridge from the field: *the ramps could be roughly
as transparent as the bridge itself.*

## Behavior

**The kerbs are seen through, at `KERB_SEE`.** They were solid, and the
deck's underside is `SOFFIT_SEE` through, so from under the arc what you saw
was two opaque rails flaring down to the ground with a rainbow washed between
them. The lowest spans wear the first rooms' colours, which are the dark
ones, so those rails read as two black ramps.

**Not `SOFFIT_SEE` itself.** They are the same question asked of two
surfaces and the answers only happen to be near each other: the belly is a
rainbow seen from the wrong side, and a kerb is a strip of one room's
colour. A kerb a shade more solid than the deck still reads as the edge of
something, which is what a kerb is for, so this is 0.62 against the belly's
0.52.

**The colour stays white.** `aim::AS_PAINTED` is the tint that tints
nothing, and spec 0118's argument for it is unchanged: the picture is the
cellar's own colour and anything but white would be the building having a
second opinion about what the cellar looks like. Only the alpha is this
spec's, and `bridge::kerb_paint` takes the rest from `AS_PAINTED` rather
than writing one again.

**The record is not weakened by it.** Spec 0118's kerbs are still a strip of
one colour a span, in the order the rooms answered, and a span is still
read off the kerb's own `u`. Letting the sky through a record does not stop
it being a record.

**Only the painted kerb.** The fallback, where there is no strip to wear,
is still `aim::KERB` through `push_material`, which is the case where the
paint did not get made at all.

## Acceptance criteria

- A kerb is seen through, and by less than the belly is. — `bridge::tests::the_rails_are_seen_through_and_still_read_as_rails`
- The belly is still dimmer than the top and still a rainbow. — `bridge::tests::the_belly_is_dimmer_than_the_top_and_still_a_rainbow`

### Verified by hand

- The bridge reads as one thing made of light rather than a rainbow in a trough. — `tests/rooms/bridge.png`, reblessed, and a closer render from the same pose put in front of Jake 2026-12-14. `media/rooms/bridge.png` is older than this until the media refresh is next run.

## Out of scope

**The ballast at the foot.** The abutments either side are earth and stone
and spec 0117 argues them that way: it is what a bridge is founded on, not
part of the bridge. They are dark in the evening the reference is shot at,
which is a question about that light rather than about these.
