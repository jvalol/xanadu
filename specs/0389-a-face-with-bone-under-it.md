# 0389 A face with bone under it

**Status:** implemented
**Date:** 2026-12-30

## Goal

Spec 0388 welded a nose into the skull and said in its own out of scope
section that one feature was a thin return on that much work. Jake: *yes,
do the brow ridge, chin, lips and cheekbones.*

## Behavior

A face was a dome with six coloured chips on it and, since 0388, a nose.
The chips are right: a brow is hair, an eye is dark, a lip is dark, and
colour is what says so. What was missing is the thing they are drawn on.
A forehead that runs smoothly into an eye has no shelf over it; a mid
face with no bone across it reads as a balloon however many parts are
stuck to it.

Four more fields, each welded in by `carve::welded`:

- **A ridge over each eye**, between the brow's own two ends, so the
  hair laid on it lies on it along its whole length.
- **A cheekbone** from beside the nose out and up to the temple. The one
  feature here that is a plane rather than a lump: what it does to a
  face is divide it, everything over it taking the light and everything
  under it falling away.
- **A chin** at `CHIN_AT`, which is where the jaw comes out of the neck
  and the one number this file has for where a chin is.
- **Two lips**, one over the mouth and one under it, with the skull
  showing between them. No crease: a hollow takes the light coming from
  over it, and spec 0388 took eye sockets out for exactly that.

### A ridge is laid along the face, not across it

The first version of all four ran a single rod between two points on the
skull, and `people::laid_across` is a whole function about why that does
not work. A line between two points on a curved face is a chord, and its
middle is inside. Over the brow's span the ellipse falls two
centimetres, so the ridge sank four millimetres into the head and
measured 1.5 proud where it was meant to be 3.

`people::ridge` lays six short lengths with both ends of each on the
face. The sag is then a sixth of a sixth, and there is no number to tune.

**And the brow ridge runs level.** It fell away at the temple at first,
which is what a brow ridge does, and which tilts the chord the hair bar
is laid on: the ridge came out five millimetres through the middle of
the brow, and `a_brow_shows_along_its_whole_length` said so. The taper is
what fades it at the temple now. The line is the brow's own, because
they are the same line.

### The lower face is fourteen millimetres tall

`CHIN_AT` is 0.20 and `MOUTH_UP` is 0.265, so everything from the mouth
to the bottom of the visible head happens in 15 mm. A lower lip takes
most of it. Two things came out of that.

The chin is a short wide ridge and not a ball: a ball sized to show at
the front of the jaw reaches below `CHIN_AT`, where the jaw has narrowed
a long way, and what hangs there is a chin on the end of a chin. And
`a_chin_stands_off_the_jaw` asks at `CHIN_AT` rather than at the chin's
own thickest point, because the lip's fillet reaches that point: the
first version of the test passed with the chin taken out of the field
altogether.

**The pair of lips welds in once and meets plainly.** Welded one after
the other, each fillet reaches into the gap between them and the two add
up, so the middle of the mouth came out prouder than either lip. They do
not touch, so the nearer of the two needs no fillet at all.

### What it costs

0.13 ms, and this one is not noise. Three runs each way, interleaved:
the village street went 8.25 ms to 8.38, the mirror corridor 12.13 to
12.26, and in both the whole of it is in describing the scene rather
than in drawing it. The field is eight parts now instead of two, and
`face_at` walks into it sixteen times a figure.

**Measured and left.** The answer is the same for everybody, so those
sixteen marches a figure are fifteen more than are needed. What makes it
not worth taking is that the fix is a list of the places a chip goes,
kept somewhere a chip is not drawn, and a second list of where something
is has cost this building more than a sixth of a millisecond has.

## Acceptance criteria

- A ridge stands over each eye and the forehead over it does not. —
  `people::tests::a_brow_ridge_stands_over_each_eye_and_stops`
- A cheekbone runs out across the face and the cheek under it falls
  back. —
  `people::tests::a_cheekbone_runs_out_across_the_face_and_the_cheek_under_it_falls_back`
- A chin stands off the jaw at `CHIN_AT`. —
  `people::tests::a_chin_stands_off_the_jaw`
- A mouth has a lip over it, a lip under it, and the skull between
  them. — `people::tests::a_mouth_has_a_lip_over_it_and_under_it`
- Nothing laid flat on the face is inside what grew under it. —
  `people::tests::the_flat_things_on_the_face_are_still_on_it`
- Nothing is cut into the skull, most of the face still is the skull,
  and the furthest thing out is the nose. —
  `people::tests::face_at_asks_the_head_and_not_the_skull`
- The brow still shows along its whole length over its own ridge, and
  the eyes still sit proud of the cheek. —
  `people::tests::a_brow_shows_along_its_whole_length`,
  `people::tests::the_eyes_sit_proud_of_the_cheek_they_are_set_in`
- And the figure anybody walks up to still matches its picture. —
  `tests::the_figure_is_drawn_close`

### Verified by hand

- The face reads as a face rather than a dome with parts on it. —
  `--fly --god --pose "-16.64 0.0 0.65 1.6 -90 -3 17" --record`, the
  figure in the mirrors at arm's length. Each of the four was rendered
  on its own against the nose alone before all four went in together.
- And the frame cost, the same pose and
  `--pose "-98.05 1.6 -30.85 0 90 0 1057"` with `--cost`, three times
  each way.

## Out of scope

**Ears, nostrils, eyelids and a philtrum.** Spec 0033's bar is somebody
who reads as a person without inviting a close look, and the mirror
corridor is the only place in this building anybody is close enough to
take one. Four features was the answer to a face being a balloon. A
fifth is answering nothing.

**A side view of any of it.** Everything here was judged from the front,
because the one place a head is seen close is a mirror you walk up to
and the mirror shows you your own front. Two attempts at a three-quarter
view in the corridor missed the figure entirely, the reflection having
moved with the camera.

**The carvings.** `Look::Carved` and `Look::Einherjar` keep
`carved_head`, per spec 0388.
