# 0420 The rail is a curve and not a row of chords

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake, off a clip riding up the bridge: *the guardrails should be
perfectly curved with the bridge, they look like clear segments with
angled joints.*

## What was wrong

The deck was cut into `PIECES` even pieces, 48 of them, and the kerb
took a count of its own off the same constant. The curve does not want
them evenly. Nine tenths of the deck is nearly straight; between
`LEVELS_AT` and the head the climb lets go of its slope and closes to a
radius of 32.4 metres, at along 0.8600, which is exactly where
`LEVELS_AT` is. So the crest got the same spacing as the straight, and
the rail left its curve there by 2.25 metres on a bar half a metre
thick, with a joint turning through 18.6 degrees. You could see the
chords.

## What was tried first and is not what shipped

Raising the count. At 320 the worst departure comes down to 5 cm and the
kink is gone in a picture, and that was built and measured before Jake
read it: *can't the rails be arcs instead of segments? … wouldn't that
be simpler?* and then *can't the mesh of the rails match the mesh of the
bridge itself so its triangles match up perfectly?*

There is no arc. A card draws triangles and nothing else, so every curve
on screen is already chords; a spline would be a second approximation of
`unit`, which is a closed form we have in full. But the other half of
the question was right twice over. The deck and the rail held two lists
of one curve, which is the drift this building keeps finding, and
spreading cuts evenly is the crude part.

## What it does

One list. `stations_along` answers where the cuts fall, as shares of the
run, and `stations` is that mapped onto the deck while `kerb_mesh`
sweeps the same shares with the ends of its own runs put in. A span or a
joint ends where the trail says, which the deck knows nothing about, so
those are the only cuts the two do not share.

There is no count. A piece runs on until the curve would leave its chord
by more than `DRAWN_WITHIN`, a tenth of the rail's thickness, and then a
station goes in. Close together at the crest, far apart along the
straight, and how many there are is an answer rather than a setting.

Read on the globe, per spec 0136, and that is what bounds the straight:
a deck that is straight in the flat frame is still bent round the ball,
and where the bridge's own curve has run out that bend is what decides
the spacing. Nothing had to be written down to stop the pieces growing
without limit.

| | stations at full reach | worst departure | worst joint |
| --- | --- | --- | --- |
| even, 48 | 49 | 2.25 m | 18.6° |
| even, 320 | 321 | 0.053 m | 3.6° |
| by the bend | 117 | 0.046 m | 5.8° |

## What it costs

Rebuilding the deck, the soffit and both kerbs, which happens every
frame while a span winds in, six seconds five times in a run. Least of
twelve rounds each:

| | a rebuild |
| --- | --- |
| even, 48 | 0.228 ms |
| even, 320 | 1.371 ms |
| by the bend | 0.419 ms |

The walk itself is the dearest part of it and the four meshes ask the
same question in the same frame, so the answer is kept and handed out
again, keyed on the bits of both arguments. Asked four times over it was
0.59 of 0.79 ms; kept, the whole rebuild is 0.419.

## Why the angle at a joint is not the criterion

Because it cannot be. Under a fixed departure a piece turns through
`sqrt(8 * DRAWN_WITHIN / radius)`, so the tighter the bend the more each
joint turns however close the stations are put: the crest turns about
six degrees at any spacing that honours a tenth of the bar. What decides
whether a facet shows is the chord, and the shading does not facet at
all, since `surface` works its normals out of the curve rather than out
of the triangles. The test keeps a loose net on the angle at 8 degrees
anyway, because that is the word Jake used.

## Acceptance criteria

- No piece of the rail leaves its curve by more than twice what the walk
  allows itself, at every reach. —
  `bridge::tests::the_rail_is_a_curve_and_not_a_row_of_chords`
- Every station of the bar is a station of the deck, bar the ends of a
  run. — `bridge::tests::the_rail_and_the_deck_are_cut_at_the_same_places`

## Verified by hand

    ./target/release/xanadu --pose "-2099.89 2205.22 26.90 2206.66 -90.0 -4.6 4.0" --spans 6 --done --fly --god

## Out of scope

The bank. It is swept over `BANK_ALONG` of its own, sits in the first
hundred metres where the deck is straight, and does not move.
