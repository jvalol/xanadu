# 0388 A head carved rather than turned

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, having seen the knight come out of a distance field: *the technique
we used for the chess knight could be used on the figures too, couldn't
it. facial features, better details in the clothing, etc.* Then, of the
first two things that went wrong with it: *drop the sockets and put
face_at on the field.*

## Behavior

A head was a lathe with six solids laid on it. The nose was one of them,
and a nose laid on a skull is two surfaces passing through each other:
they meet along a curve with no shading of its own, so one side of the
join is the skull's normals and the other side is the nose's and the
brightness steps rather than turns. That is the fault the knight had in
its muzzle, the one no number in two tables moved, and spec 0379 says why
it cannot be moved: the join is the problem, not its shape.

`people::head_field` is the skull and the nose as one field,
`carve::welded` between them. What that buys is a bridge: the ridge runs
up out of the nostrils and into the brow without ever stopping, which a
chip on a dome cannot do at all.

**The nose is cut off level under the nostrils.** A tapered rod has a
round end, and left round it hung a half-egg `NOSE_WIDE` across below its
own base, down past `MOUST_UP`. A moustache is laid at the depth of the
face, so it came out two centimetres clear of it, on the side of a nose.

**And nothing is hollowed out.** Eye sockets were the second half of the
first attempt and they lasted an hour. A hollow's upper surface faces up
into whatever is lit overhead, so what came out under the brows was two
pale almonds, which read as swelling. A socket wants its light coming
from above the face; in this building it comes off a ceiling, and in the
village off a whole sky.

### What `face_at` is now

It walks in to the field. It used to work the ellipse out from
`head_profile`, which was the whole truth while the head was a lathe of
one, and is wrong by the entire nose the moment the head has one: the
single place on a face where something laid at the wrong depth ends up
*inside* the head is the place the formula knows nothing about.

The skull's own answer did not go away, it changed jobs. `skull_at` is
where the ellipse is, and what reads it is the one thing built on the
ellipse rather than on the face: the nose. Two surfaces, one accessor
each, which is the same split spec 0387 made between a coat and the shirt
under it.

### Two and a half millimetres

The first carve looked worse than the lathe and the reasons it looked
worse were all wrong. The hairline scalloped. Every brow, eye and lip
sank into the face; the eyes vanished entirely, and the sockets were put
in partly to give them somewhere to sit. What was actually wrong is that
`skull_field` took the ellipse at the full `HEAD_WIDE` and normalised the
jaw taper against the middle of the head instead of against the ellipse
at that height, so the carved skull was 2.5 mm fatter than the lathe all
the way round.

Nothing in the picture said 2.5 millimetres. What the picture said was
that a carved head looks worse than a turned one, and two features were
designed on the strength of it. `the_carved_skull_is_the_lathes_own_egg`
is the test that would have said it in one line.

**One thing really was the facets**, and it survived the fix. A cap of
hair ran its rim flush with the scalp on purpose, because a cap standing
two millimetres proud at the rim reads as a brim. Flush is true of the
circles and not of the polygons turned from them: a facet runs the chord
between its corners, so a cap level with the skull has the skull through
it at every facet's middle. Against a lathe of the same count that never
showed, since the facets fell in the same places. The rim eases in from
the facet inset now, which at `HAIR_SIDES` is two tenths of a millimetre,
and the cap has its own count because what it sits on is smooth.

### What it costs

Nothing measurable, which was not the answer expected. Three runs each
way, interleaved, 360 frames apiece. The village street, fourteen people
in frame: 8.24 ms of work turned against 8.25 carved. The mirror
corridor, which draws the whole world eight times over: 12.12 against
12.13, of which submitting is 9.23 against 9.11. The carve itself is
0.03 s at startup.

A head is 89,000 triangles where the lathe was 576, and on this frame
that is free, because what it spends its time on is describing and
submitting rather than geometry. The marching `face_at` is free for the
same reason: sixteen marches a figure, each a handful of steps, against a
frame that is already a million triangles.

**And resolution is not a lever.** Carved at 2 mm and at 1.3 mm the
picture is the same, and the engine's four-million-cell cap floors the
spacing at 1.3 anyway. `HEAD_APART` is 2 mm because nothing is gained
below it.

## Acceptance criteria

- The carved skull is the lathe's own egg, across and through, at every
  height. — `people::tests::the_carved_skull_is_the_lathes_own_egg`
- `face_at` gives the ellipse back off the nose and the nose on it. —
  `people::tests::face_at_asks_the_head_and_not_the_skull`
- The nose stops level at the nostrils and nothing of it reaches the
  moustache. — `people::tests::the_nose_stops_level_at_the_nostrils`
- It still stands clear of the brow above it, asked of the face this
  time. — `people::tests::the_nose_stands_clear_of_the_brow_above_it`
- A cap of hair covers the skull between its own facets, not only at its
  corners. — `people::tests::a_cap_covers_the_skull_between_its_own_facets`
- The head is carved inside its box, so nothing is clipped flat. —
  `people::tests::the_head_is_carved_inside_its_own_box`
- Two fields welded meet in a fillet rather than crossing. —
  `carve::tests::a_weld_is_nearer_than_either_part_and_most_so_where_they_meet`
- The eyes still sit proud of the cheek, and a brow still shows along its
  whole length, against a face that is now a march rather than a formula.
  — `people::tests::the_eyes_sit_proud_of_the_cheek_they_are_set_in`,
  `people::tests::a_brow_shows_along_its_whole_length`
- And the figure anybody walks up to still matches its picture. —
  `tests::the_figure_is_drawn_close`

### Verified by hand

- The head reads as a head rather than as a dome with a cone on it. —
  `--fly --god --pose "-16.64 0.0 0.65 1.6 -90 -3 17" --record`, which is
  the figure in the mirrors at arm's length.
- And the frame costs the same. — the same pose and
  `--pose "-98.05 1.6 -30.85 0 90 0 1057"` with `--cost`, interleaved
  three times each way.

## Out of scope

**A brow ridge, a chin, lips and cheekbones.** These are the reason the
head is a field rather than the nose being worth it on its own, and none
of them is in yet. One feature traded against the four regressions above
is not obviously a good trade; the trade worth making is a face.

**The carvings' heads.** `Look::Carved` and `Look::Einherjar` keep
`carved_head`, which is a lathe that ends flat at the crown because a
billet does. Spec 0033's other half holds for them: a carved thing has no
face in life either.

**The daylight close-up of a villager.** `villager.png` did not move by a
single pixel under this change, because the cook's head is thirty pixels
tall in it. Spec 0387 re-aimed that picture to the front and left it at
three metres, and three metres is a room shot. The picture that holds
head work is `figure.png`, which moved 0.8%, and one reference doing one
job is the right answer rather than tightening this one until it does
both.

**The frame cost of a crowd ten times this size.** Nothing here was
measured past the fourteen people the village street has in it.
