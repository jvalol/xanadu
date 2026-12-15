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

## What a see-through rail shows, 2026-12-15

Jake, from the foot: *the guardrails leading to it seem off. the rainbow
bleeds over them or something else is wrong.* It was the rainbow, and the
bleed was this spec's own doing.

A kerb is let through at 0.86 on the top rung, so fourteen per cent of
what stands under it reaches the eye. What stands under it is the half
metre of deck each rail sits on, and `bridge::stop_at` puts the seven
stops *inside* the rails on purpose, so that strip was the picture holding
its end colour: a flat saturated primary at the full `GLOW`, two and a
half times the kerb's own paint. The rail on the red side came out maroon
and the one on the violet side came out purple, which is the rainbow
running on past the road rather than a road with an edge. Measured off a
render looking straight down at the foot: a rail texel at (109, 36, 43)
with the kerb painted (0.17, 0.145, 0.21).

**So the picture runs out where the road does.** `bridge::rainbow` fades
to nothing across the strip outside the first stop and the last, instead
of holding the end colour there. Nothing on show changes: every part of
the picture anybody looks at lies between the stops. What comes through a
rail now is the rail.

**The rails are still dark**, which is `aim::KERB`'s own argument and is
not settled here. Its note says a kerb that lit itself would read as two
more bands of the rainbow rather than as the edge of the road, and that
argument is why the bleed read as badly as it did. Whether a rail should
be light is Jake's, and it is one constant either way.

## Acceptance criteria

- A kerb is seen through, and by less than the belly is. — `bridge::tests::the_rails_are_seen_through_and_still_read_as_rails`
- The rainbow is not painted on the strip the kerbs stand on. — `bridge::tests::the_rainbow_is_not_painted_where_the_kerbs_stand`
- The belly is still dimmer than the top and still a rainbow. — `bridge::tests::the_belly_is_dimmer_than_the_top_and_still_a_rainbow`

### Verified by hand

- The bridge reads as one thing made of light rather than a rainbow in a trough. — `tests/rooms/bridge.png`, reblessed, and a closer render from the same pose put in front of Jake 2026-12-14. `media/rooms/bridge.png` is older than this until the media refresh is next run.

## Out of scope

**The ballast at the foot.** The abutments either side are earth and stone
and spec 0117 argues them that way: it is what a bridge is founded on, not
part of the bridge. They are dark in the evening the reference is shot at,
which is a question about that light rather than about these.
