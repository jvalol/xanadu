# 0210 Every bubble its own sphere

**Status:** implemented
**Date:** 2026-12-08

## Goal

The crust reads as foam rather than as a floor with a pattern on it.

## Why there is anything to fix

Jake, 2026-12-08: *another clip, now it looks like cobblestone. we want
foam.*

Four goes at this had all been goes at the pattern. The bubbles were too
small, then too hard-edged, then scattered instead of packed, then outlined
like a net. Each one was a real fault and fixing it helped, and none of them
was the fault, which is why the answer kept arriving as a different kind of
paving.

**The face only ever said how bright a texel is.** Every texel on it carried
the crust's own normal, so every bubble in the tub was lit from the same
angle by the same amount. A sheet lit that way is a patterned floor whatever
shape its cells are: cobbles if they are round and packed, crazy paving if
they are not. What says sphere is that each one catches the light in its own
place, with a near side, a far side and a glint between them.

The engine could do this with a bump map, and cannot do it here:
`push_bumped` carries no glow, and spec 0205 established that this room
cannot light the crust at all, every lamp being ten metres off and under the
water. So the lighting is baked into the picture.

## Behavior

**`spa::face_at` lights each bubble as a hemisphere.** A texel's normal
comes from its direction out from its own middle and how far across the
bubble it has got, which is already the number the film is cut from. One
fixed light, a diffuse term and a tight glint, painted in.

**Bubble sizes span tenfold rather than threefold.** The weight is cubed, so
a few middles swallow their neighbours whole and the light ones survive as
slivers between. One lattice of middles much of a size, laid edge to edge,
is the definition of a paved street.

**Each bubble's own shade barely varies**, 0.975 to 1.025. Bubbles in one
tub are all the same water and differ by the light they catch. A sheet where
each cell has its own shade is a sheet of different stones.

**One tile covers 0.42 m**, so a bubble is about 2 cm rather than 5.

Costs nothing: 18.27 ms between frames at the tub, against 18.30 before.

## Acceptance criteria

- Every bubble on the face is lit as its own sphere, where a face shaded by how far out a texel is only is not — `spa::tests::every_bubble_on_the_face_is_lit_as_its_own_sphere`
- The painted grain still tiles with no seam — `spa::tests::the_painted_grain_repeats_exactly`
- The foam still boils rather than sliding — `spa::tests::the_foam_moves_and_its_grain_moves_with_it`

## Out of scope

**A bump map, with the lighting left to the renderer.** It would be the
better answer and needs two things that are not here: a `push_bumped` that
also glows, and a room that lights the baths. Both are their own work.

**The thousand six hundred spheres sitting on the crust.** They were there
to be bubbles you could see, and the paint now does that. They are probably
waste and are untouched.
