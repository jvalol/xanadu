# 0371 An ear is a spike

**Status:** implemented
**Date:** 2026-12-28

Still true, and read off the piece rather than off an ear's own table since
spec 0379 carved the knight from a field.

## Goal

The knight's ears stop being two boxes and become two swept spikes, so they
read as ears at the distance a player is from the board.

Jake, on the knight 0370 gave a throat and a mane: *the ears do read as
rectangle slabs, that was my next thing.*

## Behavior

**They were boxes because nothing else was available.** Spec 0366 put two
cubes on the poll, leaned back and splayed out, on the same argument as the
king's cross: a lathe cannot make two of something at one height. That was
the right answer for the room seen from the doorway and the wrong one for a
piece you lean over, because a box is the same width all the way up and an
ear is not.

**An ear is a sweep like the rest of the knight.** It is widest 29% of the
way up, 6 mm across, and comes to a point 12.5 mm from its foot. Its foot is
a point inside the crest, so neither end wants a cap and no seam shows. The
two ears are the same shape placed twice, differing only in the sign of the
splay and of where they sit, which is a rotation and an offset rather than a
mirror, so both wind the same way and neither is drawn inside out.

**The lean and the splay are slopes now, not angles.** The boxes were turned
by two quaternions. A turned ring is no longer level, so its own top and
bottom sit at different heights and `silhouette`, which reads one height per
sample, would read a height that is not the height: about 0.7 mm out against
a band of 1.4. So the ring stays level and its middle walks back 0.325 and
out 0.249 for every millimetre it rises. Every part of the knight is now
read exactly where it is drawn.

**The ears leave `crown` and `crown_glyph` entirely.** They were the one
entry in each that was not a ring of blocks round an axis. `crown` is the
rook's battlement and the queen's coronet again, and the panel reads the
ears through `silhouette` with the muzzle and the mane, so there is one
account of them rather than a mesh and a drawing that have to agree.

**The knight is 1.1 mm taller**, 65.5 mm against 64.4, because the swept ear
is a little longer than the box was. `tall` reads the ear's own last row
rather than `glyph_tall`, which is where the boxes used to be counted.

## Acceptance criteria

- An ear is widest low down, under a third as wide near its top, and ends at
  a point. — `chess::tests::an_ear_is_a_spike_and_not_a_slab`
- An ear's foot is a single point, and it is inside the crest. —
  `chess::tests::an_ear_grows_out_of_the_crest`
- No part of the knight hangs over its square, the ears included. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The knight's drawing is as high as the knight, its ears counted. —
  `chess::tests::a_drawing_is_as_high_as_its_piece`
- `crown_glyph` has nothing to say about a knight. —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`

### Verified by hand

- The ears read as ears and not as slabs. — run `./stand --go chess` and
  lean over a knight on the near rank.

## Out of scope

**A cupped ear.** The section is an ellipse a little flatter than it is
broad. A real ear is a cup facing forward, which is a section that is not
convex, and at 6 mm across nothing of that would survive.

**The bishop's mitre slit.** Jake's next one after this, and still the one
thing here that wants a sweep over part of a turn with its open ends capped.

**The slot in the flat drawing.** Unchanged from spec 0370: a rung is one
span, so the panel bridges the knight's throat.
