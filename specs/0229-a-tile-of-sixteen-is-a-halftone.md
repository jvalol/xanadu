# 0229 — A tile of sixteen is a halftone

**Status:** implemented
**Date:** 2026-12-09

## Goal

Take the regular pattern out of the foam.

## Why there is anything to fix

Jake, 2026-12-09, on a clip: *it looks too regular, formulaic, crystal. there
should be chaos in the bubbles themselves, the movement of them is ok for now.*

## What it actually was

Spec 0228 had just taken `FOAM_TILE` down to 14 cm to get a painted bubble to a
bubble's size, and left `FACE_CELL` at 16 texels. That is 16 bubbles across a
tile, and a tile of 16 laid edge to edge over a drift draws as a halftone
screen by the far side of a tub. The regularity was mine, two hours old, and
the fix is that the cell came down with the tile: a bubble is still 8.8 mm and
a tile now holds 32 of them across a 28 cm square.

A bigger face would have done it too and is not affordable. Painting one costs
3.5 ms at 256 texels, every `FOAM_RATE`, and four times that is a hitch.

## And the lattice itself

Separately, every bubble sat in the middle 70% of its own cell, one to a cell,
so none ever crossed a line between two and the density never varied. They run
right across their cells and out the other side now, by `FACE_WANDER`, and
`FACE_EMPTY` of the lattice holds nothing at all, so they crowd and leave holes.
`on` already looks two cells out for a cap's owner, so one that has wandered is
still found.

This is an improvement to the face rather than the answer to what Jake saw. It
costs the directional signal: with the caps overlapping, a step along the light
moved the face 1.18 times a step across it against a bar of 1.25, so `FACE_FLAT`
went back from 0.45 to 0.30 and the per-bubble lighting with it. At a bubble's
size that reads as roundness rather than as cobbles, which is spec 0228's point
arriving from the other side.

## Acceptance criteria

- a tile holds enough bubbles to not read as a screen — `spa::tests::a_tile_holds_enough_bubbles_to_not_read_as_a_screen`
- the bubbles are not laid out one to a cell — `spa::tests::the_bubbles_are_not_laid_out_one_to_a_cell`
- a painted bubble is still the size a bubble is — `spa::tests::a_painted_bubble_is_the_size_a_bubble_is`
- every bubble on the face is still lit as its own sphere — `spa::tests::every_bubble_on_the_face_is_lit_as_its_own_sphere`

## Out of scope

- **Testing the regularity in the face itself.** Tried first and dropped,
  because it measures nothing: the face's autocorrelation falls away smoothly
  from 0.77 at one texel with no peak at the cell at all, pinned or loose,
  since the caps are many sizes and overlap. The two tests here read the
  layout and the arithmetic instead, which is where both faults were.
