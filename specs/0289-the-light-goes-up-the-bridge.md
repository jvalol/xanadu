# 0289 The light goes up the bridge

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake, having walked the thing: *make the rainbow move.*

Bifröst is a hundred metres of light and sat perfectly still. A rainbow that
does not move reads as painted plastic, and a bridge the whole building is
aimed at should not be the one surface on it that nothing is happening to.

## Behavior

**Flows of light run up the deck.** Four of them at once, each lifting the
rainbow a third over its own brightness and dropping it a third under, and
travelling at twelve metres a second. One passes you every two seconds and
takes eight and a half to run the deck, which is about twice what walking it
takes.

**Up and not down**, which is the whole of it. The bridge goes somewhere and
the light in it goes the same way.

**A sine and not a pulse.** There are no edges anywhere else on this bridge,
and a bright band with a front on it would be the one thing on it that has
one.

**The mean is the rainbow as it was.** Nothing here makes the bridge brighter
or dimmer. It only stops it being the same everywhere at once, which is why
`FLOWS_BY` lifts and drops by the same third.

**The picture has a second axis now.** It was 192 texels across the deck and
one row deep: the colours ran across and nothing changed along. It is 192 by
256, `u` across as it always was and `v` the flow, and the engine's spec 0150
slides it along `v` with time. `bridge::drift` is where that slide is worked
out and `RUN` is the metres one lap of the picture is worth.

**Negative, because a texel is read at `v + drift`.** The deck's own `v` is
nought at the foot and one at the top, so a picture that walks toward the top
is one whose drift walks the other way. Written positive the light pours down
the bridge into the ground, and that reads perfectly fine in a still.

**Wrapped, since nothing cares which lap it is on.** An hour in the building
would otherwise hand the vertex stage a number with no fraction left under
the point.

**The glow is multiplied by `CRESTS` and the picture divided by it.** The
reddest band is 2.00 against a `GLOW` of 2.00, so the picture already held it
at exactly one and a flow had nowhere to go. The crest of a flow is now where
the flat rainbow used to be and everything else is under it.

**And the belly flows with the top.** The two are one ribbon split along its
own edge, so a drift on one and not the other would be the same light
arriving at the kerb from two different places.

**Not the kerbs.** Those wear spec 0118's strip of room colours, which is a
record of which room paid for which span. A record that shimmered would be a
progress bar with an animation on it.

## Acceptance criteria

- Every one of the seven is still exactly where it was, at four places down the run, once the flow is divided back out. — `bridge::tests::every_colour_of_the_rainbow_is_still_in_the_picture`
- The light goes up, at the pace it was given, and the picture never runs out of lap to be on. — `bridge::tests::the_light_goes_up_the_bridge_and_keeps_going`
- The belly is still dimmer than the top and still a rainbow. — `bridge::tests::the_belly_is_dimmer_than_the_top_and_still_a_rainbow`

### Verified by hand

- The flows read as light going up rather than as bands sliding. — stand at the foot of the bridge and watch it.

## Out of scope

**The colours themselves moving.** The seven stops are seven places on the
deck and spec 0054 spent a change putting them where they are. What moves is
the brightness.

**A rate anybody can set.** Spec 0124's street has a key because its answer
was a look Jake had to walk through. This one has a shape with a right
answer in it, and a knob on the speed of light on a rainbow is a knob.
