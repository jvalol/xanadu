# 0211 — The foam is taller than the tub

**Status:** implemented
**Date:** 2026-12-09

## Goal

Keep the crust inside the thing it floats in, so the tub is still a tub
with foam on it.

## Why there is anything to fix

Jake, 2026-12-09, of the frame in spec 0210: *this is unreadable as a
hottub. no idea how to describe it but it's wrong.*

He is right and it is not the pattern this time either. `FOAM_THICK` was
not how deep the crust lies. It was the base of a multiply: the ridge
term over it ran from a tenth to 2.7, so 0.165 drew a crust that stood
0.35 m where it piled. Measured over the tub at 300 by 300, the deepest
was 0.351 and the mean 0.041.

The tub's shell stands `TUB_RIM`, 0.12 m, above the water. So the foam
was nearly three times the height of the thing holding it. From the rim
you saw no far rim, no far wall, no water past the first few metres and
no vessel of any kind: a white relief landscape with grey holes in it,
lit by a sun that is not in this room. There was nothing in the frame to
read as a tub, which is exactly what he said.

Three numbers claimed to be this one fact and all three disagreed. The
doc comment said two centimetres. The constant said 16.5. The crust drew
35. The comment had been wrong since the commit that tripled the value
and nothing read it again.

## Behavior

The ridge term is normalised, so `FOAM_THICK` is the depth the crust
reaches and nothing multiplies it afterwards:

    thick * FOAM_THICK * (FOAM_FILM + (1.0 - FOAM_FILM) * ridge³)

`FOAM_FILM`, 0.037, is what is left of that depth where the crust has
thinned to a film, and is the old shaping's floor over its ceiling, so
the crust's shape is unchanged and only its scale moves.

`FOAM_THICK` is 0.095. It is under the rim rather than derived from it:
how deep foam lies and how high a shell stands are two questions that
happen to have near answers, so each says its own number and a test
holds them together. The crust now reaches 0.075 where it piles.

## Acceptance criteria

- the crust never stands higher than the rim it sits in — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`
- and still reaches far enough to read as relief at all, so flattening it is not a way to pass — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`

## Out of scope

- The water and the shell taking no light while the crust glows, which is
  what is left to look wrong once the tub is visible.
- The 1,600 spheres on the crust, now plainly marbles on open water.
- Whether the foam is foam, which is Jake looking at it.
