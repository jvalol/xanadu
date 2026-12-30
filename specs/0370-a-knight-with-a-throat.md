# 0370 A knight with a throat

**Status:** implemented, and its method superseded by spec 0379

**Date:** 2026-12-28

The air under the chin, the mane and the drawing all stayed. How they are
built did not: two sweeps pushed through each other meet along a curve
that carries no shading of its own, which Jake read off a screenshot as
*the hard U shape makes the muzzle feel inverted*. Spec 0379 carves the
piece from a field instead. The criteria below are what is still
promised, reworded where they named a part that no longer exists on its
own.

## Goal

The knight gets air under its chin and a mane down its neck, so it reads as a
horse's head rather than a tube with a bulge in it.

Jake, on being told the bishop's mitre slit and the knight's detail are not
the same problem: *yes, do the muzzle and the mane.*

## Behavior

**One sweep could not have a throat.** A knight is a section swept up a
spine, one ring at each height, and the ring at a height is a single closed
curve. The muzzle was a long ring at the top of that spine, so the jaw and
the chest were the same tube and the wedge between them was solid: the
throat was a smooth ramp from the chest to the nose, which is what made it
a thumb with a nose on it. Air under the chin needs two rings at one height,
and no single sweep has that.

**So the knight is three sweeps, not one.** The body is a neck and a skull.
The muzzle is its own sweep, leaving the front of the skull and running
forward and down to the nose, with its back end buried inside the skull so
neither end wants a cap. The mane is a third, a crest following the back of
the neck. All three are built the same way, as rings at a height with the
ring's middle walking as it rises, and all three are in the piece's own
frame, so they are one `MeshData` and the draw site is unchanged.

**The body no longer reaches forward at the top.** Its front edge runs from
10.5 mm at the chest to just under 16 mm at the brow, where it used to swell
to 32 mm; the reach is the muzzle's now. That is what opens the slot. The
slot is 9.3 mm tall and up to 11.5 mm deep on a piece 59.5 mm tall, from the
nose's underside at 28.5 mm up to where the jaw runs back into the cheek at
37.8 mm.

**The nose reaches no further than it did.** 31.5 mm, against 31.8 mm
before. A piece stands on a square 70 mm across, so nothing may reach past
35 mm from its middle, and a knight already spent most of that. The change
here is the air behind the nose, not a longer nose.

**The muzzle leaves the head as the whole front of it.** The first cut was a
tube 14 mm long rooted at the brow, and it read as a fin stuck on the side
of the head rather than as a snout. A muzzle that reaches further forward
than the head has to overhang something, and what makes the overhang read is
the jaw running on from the cheek rather than a lip jutting over a hollow.
So the first ring out of the skull is 21.5 mm long, which is the head's own
section, and it narrows as it goes.

**The mane follows the neck rather than being placed beside it.** It is
read at the body's own `v`, so its spine is the body's back edge at that
height and a change to the neck moves the mane with it. It is two
millimetres into the neck and three to five millimetres proud, because two
faces in one plane that are both on show speckle as you move, and this
building has found that seven times. Its profile steps, so it is four locks
rather than a sausage.

**The drawing on the panel gains the nose and the crest and not the slot.**
`silhouette` reads all three parts now, so the drawn knight has the muzzle's
reach and the mane's lumps. The slot is not in it: a rung is one span from
one edge to the other, so a height with air in the middle of it draws as
filled. Opening it is a change to what `silhouette` returns and to the
strip of trapezoids that reads it, and it is out of scope here.

## Acceptance criteria

- The knight has air under its chin: at some height between the nose and
  the brow a slice through the piece comes back as two masses at least
  6 mm apart. — `chess::tests::the_knight_has_air_under_its_chin`
- No part of the knight hangs over the square it stands on, the muzzle and
  the mane included. — `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The mane is locks rather than one ridge, and they stand proud enough to
  see: how far back the neck reaches rises and falls at least six times,
  over at least a millimetre and a half. Spec 0379 folded the burying
  into this, since a field has no second mesh to bury. —
  `chess::tests::the_mane_is_locks_and_not_a_sausage`
- A knight is still not a lathe. — `chess::tests::a_knight_is_not_a_lathe`
- The knight's drawing on the panel carries the muzzle and the mane, so it
  reaches as far forward and as far back as the piece does. —
  `chess::sight::the_drawn_knight_carries_its_muzzle_and_its_mane`
- The knight's drawing is as high as the knight. —
  `chess::tests::a_drawing_is_as_high_as_its_piece`

### Verified by hand

- The slot under the chin reads from the player's chair. — run
  `./stand --go chess` and look at the knights on the near rank.
- The mane reads as a mane rather than a seam. — the same, from behind a
  knight on the far rank.

## Out of scope

**The slot in the flat drawing.** Said above: a rung is one span, so the
panel bridges the throat. The fix is a rung that may be several spans and a
trapezoid strip that can split and join, and the pairing across a split is
where that would go wrong. The drawn knight is no worse than it was.

**The bishop's mitre slit.** Still a cut, and still the one thing here that
wants a sweep over part of a turn with its open ends capped. Nothing in this
spec helps it, which is the answer Jake was given before he asked for this.

**Eyes, nostrils and a cut mouth.** Under a millimetre on a piece this size,
and the panel's silhouette cannot show any of them at all.

**Anti-aliasing the panel.** Jake, 2026-12-28, on the hard edges engine spec
0167 left: *if I can't tell where the anti-aliasing is, unless you mean the
edges of the pieces it's ok for now.*
