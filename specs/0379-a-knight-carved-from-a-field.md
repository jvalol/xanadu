# 0379 A knight carved from a field

**Status:** implemented
**Date:** 2026-12-29

The knight is the one piece no wheel makes, and it has now been built
three ways. Each way ended at a wall that was in the method rather than
in the numbers.

**One swept section** (spec 0356) is one closed ring at a height, so the
jaw and the chest are the same tube and the wedge between them is solid.
Jake: *the knight just looks like a thumb.*

**Two sweeps, the muzzle pushed through the skull** (spec 0370) bought
the air under the chin, and cost the curve where the two surfaces cross.
That curve carries no shading of its own: either side of it belongs to a
different surface, so the brightness steps rather than turns, and the
step is bright above and dark below, hard and curving down, which is
what the lip of a hollow looks like. Jake, on a screenshot: *the hard U
shape makes the muzzle feel inverted.* Five changes to the two tables
left it exactly where it was, because the fault was not in either table.

**One sweep with a bent axis** dodged the curve and gave back a tube.
Jake: *no, that dodges the hard u edge but now it looks like a bent
finger.*

Jake, picking the way on: *carve it from a field. it might not land but
it's worth a shot, focusing on cylinders for the oddest shape is
fruitless.*

## What is built

**The knight is a distance field.** `chess::knight_field` says how far
any point is from the piece, negative inside it, and
`blitzkit::mesh::MeshData::carved` turns that into triangles once, when
the room opens. Spec 0168 is the carving.

The field is nine rods, a plinth and five locks, welded. A rod is a line
with a round end at each end, thicker at one than the other, in a frame
stretched so its section is an ellipse: that is a neck, a jaw, an ear or
a nose depending on where it runs and how its section is squashed.
`chess::welded` takes the nearer of two fields and rounds the join over a
few tenths of a millimetre, which is what makes a fillet instead of a
crease. There is no curve anywhere on this piece where two surfaces
cross, because there are no two surfaces: there is one field.

**What the piece has that no sweep could give it.**

- A lower jaw hanging under the muzzle, which is two masses at one
  height.
- A throat that is a hollow between the jaw and the front of the neck
  rather than a ramp from the chest to the nose.
- A mouth, cut across the muzzle's lower front.
- A nostril and an eye either side, each a small shape taken out of the
  skin.
- A mane of five locks down the crest, standing proud and ending in the
  neck, with no crest mesh of its own to bury.

**Cutters sit on the skin, never inside it.** A cutter laid down the
middle of the nose does not groove it, it drills a tunnel out through
both cheeks, which is what the first mouth did. Each one's own middle is
put at the surface it is meant to mark.

**The head is welded on tight and everything else loosely.** Inside the
head and inside the neck the fillets are generous. The one join meant to
be seen is where the jaw leaves the neck, and that is held to under two
tenths of a millimetre so the throat reads as a groove and not as a
swelling.

**The panel reads the piece.** `chess::silhouette` used to ask the three
sweeps where their hindmost and foremost points were, at a quarter and
three quarters of the way round. A field has no way round to ask at, so
the outline is read off a second, coarser carving of the same field,
measured once and kept. How tall the knight stands is read the same way
rather than written down.

**Two thirds of a millimetre, not a third.** The carving is walked in
cells `chess::KNIGHT_APART` across, eight tenths of a millimetre, which
is thirty thousand triangles against the old knight's six. Half that
spacing is four times the triangles and, in a picture, the same piece.
Measured three times against the old piece, interleaved, the frame's GPU
time is 2.77 ms against 2.72, which is inside the spread of either.

## Acceptance criteria

- The piece is two masses at one height with air between them, which is
  the throat. — `chess::tests::the_knight_has_air_under_its_chin`
- It is much longer fore and aft than across at the muzzle's height, and
  its middle is not over its own foot. —
  `chess::tests::a_knight_is_not_a_lathe`
- The muzzle is narrower than the head behind it at every height it
  shares with the head. — `chess::tests::a_muzzle_grows_out_of_the_face`
- Nothing above the muzzle reaches further forward than the muzzle does.
  — `chess::tests::a_muzzle_starts_behind_the_brow`
- The mane is locks: how far back the neck reaches turns at least six
  times, by enough to see. —
  `chess::tests::the_mane_is_locks_and_not_a_sausage`
- The ears are one mass with the head low down and two above it, and
  each narrows all the way to nothing. —
  `chess::tests::an_ear_is_a_spike_and_not_a_slab`,
  `chess::tests::an_ear_grows_out_of_the_crest`
- No corner of the carving hangs over the square. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The drawing on the panel reaches as far forward and as far back as the
  piece does. —
  `chess::sight::the_drawn_knight_carries_its_muzzle_and_its_mane`

### Verified by hand

- There is no hard line anywhere on the muzzle, and the piece reads as a
  horse's head from the front, the side and behind. — the chess room, or
  `--fly --god --pose "-7.461 -0.694 -22.672 1.55 -160.0 -16.0 0.2"`.

## Out of scope

A field for the other five. They come off a wheel, a wheel is what they
are, and a lathe profile is both shorter to write and exact where a
carving is a grid away from it.

Sharp edges on the knight. One corner per cell cannot hold two normals,
so a carved crease is rounded by about a cell. Nothing on a horse's head
wants one.

Carving at load rather than at startup, and carving on the GPU. The
piece is built once and never changes.
