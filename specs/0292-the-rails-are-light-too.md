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

## The rails are light too, properly, 2026-12-15

The title of this spec was about transparency. Jake, from the foot the same
evening the run-out landed: *they're black.* They were, and this is the half
of it the earlier note left open.

**A rail lit by the hour, beside a road that makes its own light, is a
silhouette.** `aim::KERB` was 0.17, 0.145, 0.21 and argued for its own
darkness: darker than the deck and not part of it, since a kerb that lit
itself would read as two more bands of the rainbow. The argument is right
about hue and was wrong about lightness. At dusk that is black, and a black
line either side of a glowing one does say where the road stops and also
says the rail is a hole in the world.

**So the lift is a brightness and not a tint, and it is not in the
picture.** A span's colour is a byte in `bridge::span_colours`, so anything
written there over one is clamped: raised in the strip, the first attempt
at this came back with every span white and spec 0118's record of which
room paid for which span gone. `bridge::KERB_GLOWS` multiplies the whole
picture at the draw, all three channels alike, so every hue stays where it
was. `aim::KERB`, which is the foot's own unpaid span, went pale within the
byte.

**And the rail carries light of its own, corrected 2026-12-19.** The
paragraph above used to end by saying the lift put the rail a little over
one and that colour past one in this engine glows with no light on it, so
the silhouette was solved. It was not. A multiplier is a multiplier;
self-illumination here is the explicit `glow` of spec 0105, and the kerb
was drawn through a path that had none, so everything above about hue held
and nothing about darkness did.

Jake, standing on the deck at night: *why purple barriers and then black?*
Two stretches of one violet rail, (24, 0, 77) where the sky still reached
it and (11, 1, 34) where it did not. Measured on that frame the rail read
48 at night against 116 by day, and raising `KERB_GLOWS` from 1.7 to 2.66
moved it to 61 against 142: still the hour's, which is the proof the old
reason was wrong rather than merely short.

`bridge::KERB_GIVES_OFF` is the missing half. At 0.35 the night rail came
to 139 against a road at 36 to 44 and became the brightest thing on the
bridge, which is this spec's own fault in the other direction. At 0.12 it
comes to 93.

What the rail reads as now is masonry at dusk: one flat colour a span, at
less than half the road's brightness, which is what keeps it from being a
band of anything.

### And nothing is a colour too, 2026-12-19

Running the strip out to black solved the bleed and put a black band down
each edge of the road. Jake, a hundred and forty-five metres up the deck
and looking back: *the rails are colored until they shrink and become
black still guardrailing the bridge.* Where the rail is tall it covers
the strip; where it has tapered down, the strip is what you see, and a
black line along the edge of a road reads as a rail whatever it is.

Found by taking draws out of his own frame one at a time. Without the
kerbs those pixels were unchanged at (15, 13, 21); without the ballast
apron, unchanged; with the run-out painted magenta, both bars came back
magenta.

The claim this spec made when it ran the strip out was that it cost
nothing anywhere else, every part of the picture that is on show lying
between the first stop and the last and the deck's own side faces being
hidden under the skirt. Both halves hold only while the rail is at full
height.

So the run-out is `aim::KERB` lifted by `KERB_GLOWS`, which is the stone
the rail itself wears on a span no room has paid for. What comes through
a rail is still the rail, and what shows beside a low one is the kerb's
own footing. On his frame: (15, 13, 21) to (88, 91, 134) near and
(16, 11, 20) to (117, 114, 152) far.

## Acceptance criteria

- A kerb is seen through, and by less than the belly is. — `bridge::tests::the_rails_are_seen_through_and_still_read_as_rails`
- The rainbow is not painted on the strip the kerbs stand on, and the strip walks to the kerb's own stone rather than to nothing. — `bridge::tests::the_rainbow_is_not_painted_where_the_kerbs_stand`
- The belly is still dimmer than the top and still a rainbow. — `bridge::tests::the_belly_is_dimmer_than_the_top_and_still_a_rainbow`
- The lift on a rail is grey and over one, so every hue stays where it was and a rail reads against the road. — `bridge::tests::the_rails_are_seen_through_and_still_read_as_rails`
- And a rail carries light of its own, so it is not black after dark, without out-glowing the road it edges. — `bridge::tests::the_rails_carry_their_own_light`

### Verified by hand

- The bridge reads as one thing made of light rather than a rainbow in a trough. — `tests/rooms/bridge.png`, reblessed, and a closer render from the same pose put in front of Jake 2026-12-14. `media/rooms/bridge.png` is older than this until the media refresh is next run.
- How bright a rail is after dark. — Jake's own frame of 2026-12-19, rendered at nought, 0.12 and 0.35 and put in front of him. A brightness is picked by eye; the test holds the sign and the ceiling only.

## Out of scope

**The ballast at the foot.** The abutments either side are earth and stone
and spec 0117 argues them that way: it is what a bridge is founded on, not
part of the bridge. They are dark in the evening the reference is shot at,
which is a question about that light rather than about these.
