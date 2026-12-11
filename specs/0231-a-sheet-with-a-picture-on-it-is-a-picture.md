# 0231 — A sheet with a picture on it is a picture

**Status:** implemented
**Date:** 2026-12-09

## Goal

Give the foam volume, so what is painted on it stops being wallpaper.

## Why there is anything to fix

Jake, 2026-12-09, on a clip: *still looks formulaic, repetitive. like
wallpaper.* Asked which scale it reads at, he said all of it at once, which is
his first complaint of the day unchanged: foam that is a texture laid on water
rather than a substance sitting in it.

## What it is not

Three causes were ruled out by building the tub without each and finding the
picture unchanged, rather than by argument:

- **The jets' own grid.** They stand on a 2.2 m square lattice and feed the
  foam field. Taking that contribution to nought changes nothing visible.
- **The field having nothing in it bigger than a metre.** Two octaves below the
  old lowest one, carrying most of the weight, changes nothing visible.
- **The tile repeating.** A face four times wider at the same bubble size, so a
  quarter as many repeats across the tub, changes nothing visible. Spec 0230's
  warp was aimed at this and was aimed wrong.

Each of those is a real property of the thing and none of them is what he is
looking at.

## Behavior

What is left is that the crust is smooth. Its edge against the water is a lace
with no thickness, its top is flat, and nothing stands up off it anywhere, so
whatever is painted on it is wallpaper by construction.

`spa::lumps` stands about twelve thousand real bubbles on the mass, two to
seven centimetres, sunk to their middles in the sheet they sit on. They are the
few big ones that sit on top of any heap of foam, and their whole job is to be
in its outline. They are gathered by a slow field, so the mass is lumpy in
places and nearly smooth in others.

**On the mass and never on the water.** Spec 0227 put loose bubbles on the open
water off the crust's edge and Jake called them balls floating on it, which
they were. A ball by itself on a flat surface is an object; the same ball among
a thousand others on a heap of foam is the heap being lumpy. Each is thrown up
to half a cell off the point that was tested, and half a cell from the
shoreline is open water, so near the edge the thickness is asked again where
the bubble actually lands. Without that, 44 of the first 12,217 sat on the
pool.

They are worked out when the crust is, on `FOAM_RATE`, and only within
`LUMP_NEAR` of the eye: 1.5 ms there, and 1.7% of a render's wall time to draw
(12.81 s against 12.59 s over three interleaved rounds).

## Acceptance criteria

- no bubble stands on open water — `spa::tests::every_bubble_stands_on_the_mass_and_none_on_the_water`

## Out of scope

- A test that they are gathered rather than evenly pebbled. Three ways of
  measuring it were tried and an even scatter passed two of them, because the
  spread in bubbles per patch comes mostly from how thick the crust is there,
  and the third found no half metre of this tub that is thick corner to corner
  to measure in. The claim is real and visible and is left to the window.
