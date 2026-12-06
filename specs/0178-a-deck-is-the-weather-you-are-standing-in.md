# 0178 A deck is the weather you are standing in

**Status:** implemented
**Date:** 2026-12-05

## Goal

A cloud deck lags in how much cloud it has and not in what colour that cloud
is, so the three layers of a sky are one weather at three heights.

## Why there is anything to fix

Jake, on the ball: *fix the clouds*.

What the ball draws over the field, the garden, the pond and the bridge is a
row of near-black ellipses with a crisp rim and nothing inside them. They
read as stones hanging in a blue sky.

They are the stratus deck. Rendered one deck at a time, cumulus and cirrus
both read as cloud and stratus alone is dark, and the number says why:

| deck | lags | cover it reads | cloud it paints |
| --- | --- | --- | --- |
| stratus | +0.22 | 0.843 | 0.35, 0.37, 0.42 |
| cumulus | 0.00 | 0.516 | 0.94, 0.95, 0.97 |
| cirrus | -0.17 | 0.317 | 0.94, 0.95, 0.97 |

At the hour every outdoor picture is blessed under, the sky's own cover is
0.516, which is a fair day. A fifth of a day earlier it was 0.843, which is
nearly a storm. `tinted` runs the cloud colour from 0.94 at a cover of 0.60
to 0.26 at 0.88, so a deck a fifth of a day behind paints a storm's cloud in
a fair blue sky with the sun out.

**Spec 0140 asked for the lag and meant the cover.** Its own words are that
the three do not thicken and clear together, and thickening and clearing is
cover. The colour went with it under a line saying a deck carrying
yesterday's weather is yesterday's colour, which sounds right and is not: a
cloud's colour is what it looks like under the light there is now, and you
see the cloud and the sky behind it in one frame.

## Behavior

**`sky::deck_overhead` takes the cover from the deck's own hour and the
cloud colour from the sky's.** One call site and one line. The three decks
go on thickening and clearing at their own pace, and they are all lit by one
day.

**Nothing on the flat world moves**, this being read only by the round
branch of the cloud draw, and nothing under a pinned or held sky moves
either: a pinned sky is that sky at every hour, so both halves of the sum
read the same weather. The four weathers' own pictures are byte for byte
what they were.

## What it changed

Seven of the thirty-three round references, all of them outdoors at a
rolling sky:

| | moved | | moved |
| --- | --- | --- | --- |
| bridge | 11.8% | pond | 5.7% |
| horizon | 11.5% | village-cook | 4.4% |
| village-common | 6.1% | garden | 0.7% |
| field | 4.3% | | |

## Acceptance criteria

- No deck paints its cloud a colour the sky it hangs in is not. —
  `sky::tests::a_deck_lags_in_how_much_cloud_and_not_in_its_colour`
- And the lag is still a lag: the decks' own cover comes apart from the
  sky's. — the second half of that test. Taking the lag out entirely passes
  the first half and fails this one.
- Every room picture holds on the ball. — `ROUND=1 cargo test --release`
- Every room picture holds on the flat world, unchanged. —
  `cargo test --release`

### Verified by hand

- The seven frames, each against the reference it replaced, at four times
  the picture's own size.
- The horizon frame with one deck shown at a time, which is what named
  stratus.

## Out of scope

**`Deck::lags` itself.** 0.22, 0.00 and -0.17 are what they were; what moved
is which of a deck's two readings that number applies to.

**The puff billboards.** `sky::puffs` and the draw behind `PUFFS` are an
unfinished third draft of the cumulus deck and are off. They take their
colour the same way the sheet does and will want the same answer, but they
draw nothing today and nothing here turns them on.
