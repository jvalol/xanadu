# 0184 The cap is a quarter of a lap that moved

**Status:** implemented
**Date:** 2026-12-06

## Goal

`field::FILLS_NO_FURTHER` says what it actually is, and the test that was
meant to hold it can fail.

## Why there was anything to fix

Spec 0146 capped the field at five hundred metres to take a stutter out, and
wrote down why that number: a quarter of the lap, which is where the default
world's horizon tops out, so the cap never bites on the world every picture
is taken of.

The lap it is a quarter of is `WRITTEN_ON`, two kilometres. The world is
`AROUND`, twenty. A quarter of this world's lap is five thousand, so the cap
is a tenth of what its own reason claims and it bites at 39.7 metres of
height here, and at 0.6 on a world of 213 kilometres, where you are past it
standing in the garden.

This is spec 0179's disease in a fourth place: a number written off the lap
the game was written on, left behind when the lap moved.

**The test agreed with it throughout.** It asserted the cap equalled a
quarter of a lap computed from `318.309_88`, written as a literal. That is
`WRITTEN_ON`'s radius. So it computed five hundred, agreed with five hundred,
and went on agreeing after the world became ten times bigger. The literal
appears nowhere else in the repo. Its sweep over radii opened with the same
number, under a comment saying the cap never bites on the world the game was
built for.

## Behaviour

`world::horizon_most` is the furthest the horizon ever reaches on this world,
`radius * pi / 2`, since `dips_by` tops out at a right angle. Written once
because the cap's reason and the test were each deriving it, and each
deriving it from a radius that had stopped being this world's. Only the test
calls it, the cap's reason carrying the number as prose, so it is `cfg(test)`
the way `world::around` is and for the reason written there.

The cap stays five hundred. The walk is what the stutter was and spec 0146's
measurements are what that number bought.

**What it costs is scatter and not ground.** The ground on a round world is a
whole sphere per spec 0136, so there is no edge to reach and no gap at any
height. This bounds the walk `cells_round` makes, so what stops at five
hundred metres is trees: at 213 kilometres the last three hundred metres
before the horizon stand bare, on foot.

## Acceptance criteria

- The cap is under this world's own horizon limit, so it bites rather than
  costing nothing. — `field::tests::the_field_fills_no_more_ground_than_it_is_allowed`
- The walk stays bounded at every radius and every height. — the same test,
  which is what spec 0146 wrote it for.

### Verified by hand

Nothing to look at. The frames this began as a hunt for turned out to hold no
fault: what read as the ground running out at 45 and 90 metres up is the
ocean, `land::Kind::Ocean`, and what read as daylight under the far hills is
a lit shore, 86,118,158 against a sky of 111,155,212 six rows above it. The
213 kilometre world's straight ground edge is that world's horizon, which is
nearly straight because the curve is so slight. Said here because the hunt
is what found the constant, and because the next reader deserves to know the
pictures were clean.

The new assert was watched failing under `RADIUS=318.30988`, which is the
world the old claim was true on: it reports the horizon topping out at 500.0
against a cap of 500.0. That is the exact condition the old test could not
see, since it was that world's arithmetic either way.

## Out of scope

**Raising the cap.** Five hundred is a cost decision with spec 0146's
measurements behind it, and the walk is a square of cells: five thousand is
a hundred times the cells and the stutter back.

**A second assert on the height where it bites.** Written and then taken out
rather than kept: the cell bound already holds the cap under 560 metres on
this world, and every cap it allows bites under fifty, so the assert could
not fail anywhere the others did not fail first. The number is prose on the
constant instead.

**Folding `AROUND` and `WRITTEN_ON` together.** Still spec 0179's out of
scope and still Jake's. This is the fourth site found by looking rather than
the fix for all of them.
