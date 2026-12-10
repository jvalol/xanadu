# 0252 — The walls are tiled

**Status:** implemented
**Date:** 2026-12-10

## Goal

Make the baths read as a swimming room rather than a polished box.

## Why there is anything to fix

Jake, twice: the walls look highly reflective.

The first read was the specular and it was wrong. Rendered with the
strength at **exactly nought** the wall looked the same, which is what
settled it. A wall of one flat colour reads as polish whatever its
highlight does, and the only tiled surface in this room was the pool's own
lining.

Two things were true underneath.

**The highlight was doing the room's lighting.** Every push in the engine
hands out a strength of one at a shininess of 32, and 32 is a wide enough
lobe to smear across a whole wall at a grazing angle. Looking down the
length of this room, that smear was most of what lit it. With it switched
off the room went to a dark blue box, which is the room's actual light.

**The sconces were not lighting the wall they hang on.** `LAMP_RANGE` was
2.9 against a `SCONCE_STEP` of 5.5, so each fitting lit a bubble that did
not reach its neighbour.

This was first put down to the engine's lamp cap, from a comment in
`main` saying the engine carries 64. It carries 128, since 2026-11-09, and
the comment is stale. Counted in Jake's own frame: **15 lamps pushed
against a cap of 128.** The cap was never the constraint and raising it
would have done nothing.

## Behavior

`spa::facing` lays a tiled quad on each run of wall between the band over
the dado and the cornice, off the same picture, the same counting and the
same lay as the pool's lining, because it is the same tile. It steps round
the sauna the way the dado does.

`STONE_SHINE` is 110 and `STONE_GLOSS` 0.22: a defined highlight rather
than a sheen, and tile rather than glass.

The light the wall needed came from `DIM`, the room's own share of the
indoor fill, which goes from 0.11 to 0.30. `LAMP_LIT` goes to 1.2 and
`LAMP_RANGE` stays at 2.9.

Nine metres of reach was tried first and is wrong. A lamp here casts no
shadow, only two in the building may, so past the thickness of a wall it
lights the next room through it: at nine, the bridge, the cellar, the
field, the garden, the pond and the skies all moved. The picture tests are
what said so, and 2.9 is how far a lamp in this room can reach and stay in
it. The fill has no such problem, because it is the room's own.

Jake on the colour it leaves: the blue is nice.

## The one that cost the afternoon

`looks` in this pair of lists is the axis the wall lies on, and it reads
like the way the wall faces. Written the way it reads, all five quads were
built, uploaded and drawn, and not one was visible, because the room was
seeing their backs. Nothing complained: not the build, not the tests, not
the renderer.

`lining` has carried that convention since it was written. The test holds
`facing` against `wall_runs`, which is the one place that says which side
of a wall the room is on.

## Acceptance criteria

- the wall tiling lies on its wall rather than in it, faces into the room, and steps round the sauna — `spa::tests::the_wall_tiling_lies_on_the_wall_and_not_in_it`

## Out of scope

- `lining`'s own four sides, which are laid with the same convention and
  may have two facing out of the pool. Worth looking at; not worth changing
  the pool's appearance on the way past this.
- The tile picture, which is the pool's and comes out green against
  `SPA_WALL`. If the walls want their own, that is a picture and a constant.
- Sconces that light further than 2.9 m, which would want shadows they
  cannot have, or more fittings at the reach they have.
