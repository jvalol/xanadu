# 0142 Cloud that comes off the water

**Status:** implemented
**Date:** 2026-12-02

## Goal

The sky has a reason in it: the sea carries cloud and the desert mostly does
not, and it stays that way because the deck that says so stands still.

## Why there is anything to fix

Spec 0140 rolls each deck's cover out of noise and spec 0141 gave the world
oceans and deserts, and the two had nothing to do with each other. A desert
was as overcast as an ocean, so the pattern in the sky was a pattern and not a
consequence.

Jake, from a ring, before any of the ground existed: *there's very little
water so how could there be clouds.* That is the whole argument. Cloud comes
off water.

## Behavior

**A deck says how much of its field the ground decides.** `Deck::brewed` is
nought for weather and most of the way to one for the sheet. `land::brews`
reads the height and damp fields that spec 0141 already keeps, so water is
one, dry land is a little over a third, and a coast's width of weather lies
between them. Read off the fields and not off `land::at`'s kinds, because a
kind has an edge and this must not: a cloud field that stepped at every
coastline would be the continents stamped on the sky.

**Mixed into the field and not added to the cover.** Everything downstream
then reads it without being told. `deck_spans` stretches this deck onto the
sky's own range the way it stretches every other, which is what gives a field
that is two thirds ocean a middle. The first build added it to the cover
against a half instead, and two thirds of a world at one is a lift under the
whole sky rather than a pattern in it: what it drew was a solid overcast with
clear holes punched over the continents.

**The sheet is the marine layer, and the marine layer does not turn.** A shell
at `TURNS` goes a third of the way round the world in a minute, so a deck tied
to its own ocean is over a continent before you have finished looking at it.
The lowest deck stands still and the two above it cross as they did.

**Which is why it is the sheet rather than a fourth deck.** A standing deck of
its own wanted a height, and spec 0140 holds the heights a factor and a half
apart or two decks read as one; twenty-two under thirty is within half again.
The sheet was already the lowest, already the broad soft one, and a marine
stratus is what it is.

**It takes a share of the sky's cover rather than adding to it.** Spec 0140
makes a share an exponent, so the three still leave `1 - cover` clear between
them: 0.40, 0.40 and 0.20 against the 0.20, 0.55 and 0.25 they were. A world's
total cloud is what the weather asked for and two fifths of it now has a
reason.

**And not the whole of the sheet's own field.** `brewed` is 0.85 and not one.
A sheet with no weather in it at all is the coastline printed on the sky and
never anything else.

Measured on the sheet at the weather's own fair cover: 34% of the sea is under
it and 9% of the desert.

## Acceptance criteria

- The sea's own deck carries several times the cloud over water that it
  carries over
  desert. — `garden::tests::the_sea_carries_the_cloud_and_the_desert_does_not`
- And it carries at least the cover it was asked
  for. — `garden::tests::the_sea_carries_the_cloud_and_the_desert_does_not`
- The decks that carry weather cross, and a deck that stands still is one the
  ground
  decides. — `garden::tests::the_decks_cross_rather_than_keeping_station`
- The three shares still sum to
  one. — `garden::tests::the_decks_divide_the_sky_s_cover`
- And the heights still differ by a factor and not a
  margin. — `garden::tests::the_decks_are_layers_of_the_air`

### Verified by hand

- **The globe from a ring**, which is where the cloud had no reason in it.
- **The sky from sixty metres over the roof**, which is unchanged.

## Out of scope

**Weather that moves and still comes off the sea.** What moves here is the two
turning decks, and they know nothing of the ground. Carrying a tie and a drift
on one deck wants two shells where there is one: the GPU cost of that was
measured at 0.06 ms, so what stands in the way is the second picture and the
second field, not the drawing.

**Cloud that knows the hour.** Land brews by day and the sea by night, and
neither this nor spec 0140's clock says so.

**Rain, and anything under the cloud.** The sheet is a cover and a colour.
