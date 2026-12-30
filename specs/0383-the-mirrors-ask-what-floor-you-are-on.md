# 0383 The mirrors ask what floor you are on

**Status:** implemented
**Date:** 2026-12-30

## Goal

The corridor of mirrors is the dearest room in the building to draw: each of
its two mirrors is `DEEP` copies deep, and every copy is the whole world
rendered again into a target. It is asked for only when some of its glass can
actually be seen, and being on another floor is one of the ways it cannot.

## Behavior

Four questions, and the room is drawn only when all four say yes:

- you are not out of doors, since the corridor has no opening to the sky;
- you are above the corridor's floor;
- you are within `as_far_as_it_is_seen` of the glass;
- the glass is in the frustum.

`mirrors::above_its_floor` is the second. It is true because the corridor has
a floor with no opening in it, so an eye under that floor has none of its
glass in view however near it stands and whichever way it faces.

It asks about the floor and not about the room, because the bookcase opens: a
body in the nook sees down the corridor through the door, and gating on being
inside the corridor would pop the reflections on as you stepped through.
Spec 0384 adds the question about that door, and takes the lid off this one.

The same question gates the figure of you, which stood in the corridor for the
same reason and by the same footprint test.

## Acceptance criteria

- An eye at the billiards table is indoors and within `as_far_as_it_is_seen`
  of the glass, and is under the corridor's floor. A body in the corridor and
  one in the nook are both over it. —
  `mirrors::tests::nothing_under_this_corridor_is_asked_to_draw_it`
- The gate asks the question rather than only naming it in a comment. —
  `tests::the_mirrors_ask_what_floor_you_are_on`

### Verified by hand

- The billiards room costs what the rest of the cellar costs. Run

  `--fly --god --cost --pose "-22.15 -3.0 -8.2 1.55 180.0 -20.0 0.3"`

  against the same aim across the table. Before this they were 16.7 and 4.1 ms,
  the first with worst frames of 31 to 58; both are 4.1 now, worst 4.8.

- The corridor and the nook still show their mirrors. Run `--go mirrors` and
  `--go nook`.

## Out of scope

The nook pays the eight renders whenever the glass ball is in its frustum,
which is most of the time it is facing west. That is the three older questions
working as written, and whether a shut bookcase should cut it is a separate
question about the door rather than about the floor. Jake asked for it the
same night: spec 0384.
