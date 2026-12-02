# 0143 A deck that stands and crosses

**Status:** implemented
**Date:** 2026-12-02

## Goal

Every deck answers to the ground under it, not only the lowest one, and the
weather still crosses the world.

## Why there is anything to fix

Spec 0142 tied the sheet to what the sea brews and left the two decks above it
as pure weather. A deck tied to the ground cannot turn, and a deck that carries
weather must, so one shell could only be one of the two.

What that left was a desert clear of the sheet and as overcast as anywhere in
everything above it. The tie held at one height out of three.

## Behavior

**A deck is a height and two fields.** `Half::Stands` carries what the ground
brews and does not turn; `Half::Turns` carries the weather and crosses at the
deck's own rate. Both hang at the deck's own height: the engine orders two sky
runs against each other by nothing at all, per spec 0018, so a radius between
them would be a claim about which is in front that nothing keeps.

**A deck's share divides between its halves**, by `Deck::stands`. Shares are
exponents, per `half_cover`, so `s * t` and `s * (1 - t)` together leave
exactly what `s` left: cutting a deck in two does not move the sky's total
cover by a thousandth.

**And so does everything else that was a cap on a deck.** Two were missed on
the first build and both were found by tests that already existed.

`Deck::most` is what one layer may close. Capped at it, both halves let a deck
close twice what it is allowed: at the sky's own worst, six shells each at
their deck's ceiling left 0.4% of the world open. The ceiling takes the same
exponent as the share, which took it back to 5.7%.

The push past solid, where the weather asks for a cover over one, was handed
to every deck whole. Handed to six that is twice the push asked for. On its
own it moved nothing measurable at the worst sky, the ceilings being what bind
there, so it is corrected because it is wrong and not because it showed.

**The ground's own half is drawn at a quarter of the area.** Most of that
field is `land::brews`, whose finest octave is twelve cells over the whole
ball. The weather's half keeps the full picture.

**And the tie is loose enough that three layers are not one cloud.**
`Deck::brewed` is 0.62, 0.52 and 0.42 rather than near one. Three standing
halves all strongly tied to one ground are the same shape at three heights,
which `no_two_kinds_of_cloud_are_one_sky` catches at a mean difference of
0.035 against the 0.05 it wants. What keeps them apart is the noise inside
them, and that noise is also what puts cloud over deserts.

So the tie's strength has a ceiling, and it is `brewed` rather than `stands`.
Measured at the weather's fair cover: the sea is lidded over half of itself
and the desert under a third, 1.7 to one where Earth's ocean against its
Sahara is nearer five. Pushing `stands` from 0.85, 0.65, 0.45 up to 0.92,
0.88, 0.72 moved the ratio from 1.73 to 1.78 and took the share of sky that
travels from a third down to a seventh, which is a worse sky for no gain.

**What the open sky is for.** At the sky's own worst the world is a sixteenth
open where it used to be a sixth, and 68% of that open sky now stands over
land against the 49% that falls there by area alone. The share came down and
the claim got stronger: a lid over an ocean with its continents showing is not
a gas giant, and a number alone could not tell those apart.

Six shells rather than three cost 0.06 ms of GPU, measured at nine hundred
metres out.

## Acceptance criteria

- The whole sky carries several times the cloud over water that it carries
  over
  desert. — `garden::tests::the_sea_carries_the_cloud_and_the_desert_does_not`
- An overcast world is not a closed one, and what is open stands over its
  ground. — `garden::tests::an_overcast_world_is_not_a_closed_one`
- A deck's halves divide its share, its ceiling and its push, so the sky's
  total is what it
  was. — `garden::tests::the_decks_divide_the_sky_s_cover`
- No two shells in the sky are one
  field. — `garden::tests::no_two_kinds_of_cloud_are_one_sky`
- The decks that carry weather cross, and a deck that stands still is one the
  ground
  decides. — `garden::tests::the_decks_cross_rather_than_keeping_station`

### Verified by hand

- **The globe from a ring**, where the continents now show through.

## Out of scope

**A tie strong enough to match Earth's.** It wants the three standing halves
to read the ground differently rather than to read it harder: at three
smoothings, or against the sea, the damp and the cold in turn. Reading it
harder makes them one cloud.

**Weather that thins as it crosses a desert.** The turning halves know nothing
of the ground and cannot: that is one field modulated by another at the
fragment, and the cut reads one picture.
