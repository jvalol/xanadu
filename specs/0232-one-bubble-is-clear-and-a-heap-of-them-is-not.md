# 0232 — One bubble is clear and a heap of them is not

**Status:** implemented
**Date:** 2026-12-09

## Goal

Let the bubbles blend into the water they are made from, and let a clump be
thicker than one.

## Why there is anything to fix

Jake, 2026-12-09, with two photographs of his own tub: *see the way the bubbles
merge and blend with the water they're made from? And how translucent they are
alone but when together in clumps the transparency thickens?*

The bubbles spec 0231 stood on the crust were opaque white, so one by itself
off the mass was as solid as the middle of a bank, which is the thing he
rejected in spec 0227 by another road.

## Behavior

A bubble is drawn at `LUMP_THROUGH`, which is short of full. The engine wants
nothing else: any instance short of full goes in its see-through pass, far side
then near with the depth write off (blitzkit's spec 0018). So one of these is a
clear dome with a highlight on it, and six piled up come out nearly solid,
without anything counting them. The second half of what he asked for falls out
of the blend rather than being arranged.

The colour is composed in `spa::lump_tint` and not where it is pushed, so the
test asks the same place the game does.

It costs nothing measurable: 13.15 s against 13.11 s over three interleaved
rounds of the same render.

## What was tried first and taken out again

Carrying the same idea into the crust, by giving each of `FOAM_BANDS` its own
alpha and its own whiteness, so a shoreline two bubbles deep read as water with
a sheen and a bank read as solid white.

It is the right idea in the wrong place. A band is a draw, so a band boundary
is a hard edge along the crust's own 12.9 cm grid, and the moment two
neighbouring bands differ in opacity that staircase is on screen. Eight bands
instead of four made the steps smaller and still visible, and by then the sheet
had dissolved far enough that the bubbles standing on it were balls floating on
water again. Thickness is per vertex and opacity is per draw, and no number of
bands makes those the same thing.

## Acceptance criteria

- the engine draws each bubble see-through — `spa::tests::a_bubble_is_drawn_see_through`

## Out of scope

- The crust's own translucency, for the reason above. It wants a per-fragment
  handle on thickness, which `blitzkit::mesh::Vertex` has nowhere to carry.
