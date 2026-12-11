# 0215 — The bubbles live

**Status:** implemented
**Date:** 2026-12-09

## Goal

Give every painted bubble a life, so the grain on the crust swells, goes,
and hands its ground to its neighbours.

## Why there is anything to fix

Jake, 2026-12-09: *the shell reads as textured and lighted flatness, also
it moves as though it's just a sheet, real bubbles grow and pop into and
over each other.*

He is right and the cause is one line of start-up code. `foam_face` was
baked once into a texture and never painted again, so every bubble in the
tub was the same bubble for as long as the game ran. All the motion the
foam had came from the crust's shape boiling under it and the grain's uv
sliding over the water. A fixed picture pulled about is a printed cloth,
which is what a sheet reads as however it is lit.

Nothing about the lighting or the pattern could have answered this, and
four earlier rounds of both are the evidence.

## Behavior

**A bubble is a weight in a lattice**, and its weight is how much of the
sheet it holds. So a life is a weight that swells and then goes:
`spa::swelling` eases up over `FACE_GROWS`, holds, and falls cubed over
`FACE_POPS`, on a life of `FACE_LIVES` seconds with a phase of its own.

What a neighbour does when one goes needs nothing written down. The
lattice hands the ground to whoever is nearest, which is bubbles growing
into each other and over each other, said once.

**And which bubble, not only which place.** A place that kept its middle
and its size would replace a popped bubble with the very bubble that just
went. The turn it is on goes into the hash, so the one that grows where
the last one was is somewhere else and some other size. It moves at the
moment both are nothing, which is the only moment nobody can see it move.

**`spa::Bubbles` is the lattice at one moment.** The face is 65,536
texels and the lattice is 256 bubbles; read straight, every bubble was
worked out 256 times over and a painting took 8.1 ms on one thread. Built
once and read, a painting is 1.1 ms, which `FACE_RATE` spends ten times a
second. The painting runs in bands on as many threads as there are, and
the bands are rows, so they go together in order with nothing to merge.

`Renderer::write_texture` already existed, so nothing in the engine had
to change.

## Acceptance criteria

- a bubble's weight runs from nothing to all of it and back, and the face is a different face a second later — `spa::tests::the_painted_bubbles_swell_and_go`
- and barely changes over a five hundredth of a life, so what that reading sees is lives rather than noise — `spa::tests::the_painted_bubbles_swell_and_go`
- the grain still tiles without a seam, now within a byte rather than exactly — `spa::tests::the_painted_grain_repeats_exactly`

## Out of scope

- The crust's relief, which spec 0212 capped under the tub's rim and
  which is a slope of about one in thirteen. Some of *flatness* is that
  and it cannot grow without standing over the rim again.
- The baked light, which still uses one fixed sun that is not in this
  room, because `push_bumped` carries no glow.
