# 0144 Three readings of one ground

**Status:** implemented
**Date:** 2026-12-02

## Goal

Each deck reads the ground at its own scale, so all three can be tied hard to
it and still be three layers.

## Why there is anything to fix

Spec 0143 gave every deck a standing half, and then had to keep the tie loose:
`Deck::brewed` at 0.62, 0.52 and 0.42. A deck tied hard to the ground is the
ground's own shape, so three tied hard are the same shape at three heights and
the sky has one layer in it. `no_two_kinds_of_cloud_are_one_sky` caught that at
a mean difference of 0.035 against the 0.05 it wants.

## Behavior

**The ground is read at a scale.** `land::brews` takes how finely to read it.
`garden::rolling_between` already takes how many cells each octave has, so
asking for a fraction of them is the same field with its features made larger.
There is nothing to blur and nothing to store: a broad reading costs what a
sharp one does.

**`land::SHARP` is the ground at its own size**, which is how the terrain
itself is cut from it. `Deck::reads` is one for the sheet, 0.75 for the
cumulus deck and 0.55 for the cirrus. A marine sheet follows a coastline and a
band of cirrus follows a climate.

**And the home cap holds at every scale.** `land::homed` is a function of the
direction and not of the noise, so the arcade's cap is land however broadly
anybody reads it.

**What it bought, and what it did not.** `Deck::brewed` goes to 0.88, 0.84 and
0.80 with the layers' mean difference at 0.164 against the 0.05 required,
where before it was 0.035 at 0.85. That is the whole of what the scales buy,
and it is differentiation rather than tie strength.

The whole sky's lidded ratio went **down**, from 1.73 to 1.50, because cloud
tied to a broad reading crosses a coastline instead of stopping at it. That is
what a broad reading means and what high cloud does. The sheet's own tie is
the one to read: 60% of the sea under it against 22% of the desert.

**What stops the tie being tighter is the weather's own swing.** `SYSTEMS`
moves a deck's field by four fifths either way, where the field spans about
half that after stretching, so wherever the weather is thick it carries a
desert over the cut whatever the ground says. Measured by taking `SYSTEMS`
from 1.6 to 0.5: the whole sky's ratio went from 1.50 to 2.7.

It is left at 1.6. Lowering it thins the sky everywhere rather than
redistributing it, which a frame from a ring shows plainly, and it is a number
Jake set by eye against a complaint of his own.

## Acceptance criteria

- The sheet carries several times the cloud over water that it carries over
  desert, and the whole sky still carries
  more. — `garden::tests::the_sea_carries_the_cloud_and_the_desert_does_not`
- No two shells in the sky are one
  field. — `garden::tests::no_two_kinds_of_cloud_are_one_sky`
- The building's cap is land at every scale anybody reads it
  at. — `land::tests::the_building_stands_on_land`

### Verified by hand

- **The globe from a ring**, where the cloud now varies at three sizes rather
  than one.

## Out of scope

**A tie as tight as Earth's.** It wants the weather's swing to stop competing
with the ground, which is a change to how cover is asked for rather than to
how the ground is read.

**Reading anything but height and damp.** Temperature would separate the decks
further and give the ice its own weather, and there is no temperature field.
