# 0183 The frame holds what was laid over it

**Status:** implemented
**Date:** 2026-12-06

## Goal

The two things this building draws over the whole frame, spec 0182's cloud
wash and spec 0133's crossing seal, are each held by a test.

## Why there was anything to fix

Neither was held by anything, and the suite was green both times.

`picture::drawn_looks_right` takes a scene and a camera. The quads are a
`Geometry` it never asks for, so every reference in this repo is the 3D half
and only the 3D half. Spec 0133's seal has been outside the suite since it
was written in that knowledge; spec 0182's wash was written, blessed against
two new reference pictures, and only then found to be absent from both.

The seal is the harder loss of the two. Mid-crossing the world is meant to be
gone, so a seal that stopped drawing shows the half turn it exists to hide,
and the one frame of this building that has nothing else in it is the one
nothing was watching.

## Behaviour

`Geometry::vertex_data` is public, per the engine's spec 0139. The two tests
read back the corners that were pushed and ask what colour they are, which
for a full-window quad is the whole of the effect.

**The cloud test compares the wash against the sky, not against a number.**
`sky::in_the_cloud` at the eye the arcade actually used is what the quad has
to carry, so the test holds the path from the field to the frame and holds
nothing about what cloud is the right colour, which is the sky's own
business. It also asserts the fog it found is over 0.9, because the same
comparison passes with both sides at zero.

**Where the deck is thick is said once.** `sky::fogged_most_and_least` walks
`deck_spans`' own spiral and gives the thickest and the clearest place on a
deck, and both this test and `sky::tests::the_fog_is_where_the_sheet_is` ask
it. A second scan written here is a place the two could come to disagree
about which place is which.

**The eye is placed and not driven.** `turned` is the identity unless you are
riding, so `over` is straight up and `looking_from` is `eye + EYE` off the
ground over the arcade's own x and z. Setting those three fields puts the eye
exactly where the scan was asked, on either world.

## Acceptance criteria

- The thickest place on a deck lays a wash over the frame whose colour is the
  cloud at the eye. — `tests::the_cloud_reaches_the_frame`
- It covers the window, corner to corner. — the same test.
- The clearest place on the same deck lays nothing, the cellar lays nothing
  however high the building stands, and the garden lays nothing. — the same
  test.
- The crossing's own turn seals the frame, to the colour the world goes out
  to. — `tests::the_fold_reaches_the_frame`
- Before the crossing begins, nothing. — the same test.

### Verified by hand

Nothing new. Both effects were looked at before they were held: spec 0182's
ladder of poses, and spec 0133's crossing, which Jake has walked.

Each assert was watched failing on 2026-12-06, with the fault put back after:
the wash multiplied to zero, the indoors check taken out, the quad built at
half the window, the seal's threshold raised past anything `seals` returns,
and the seal's colour set to white. Each broke the one assert it was aimed
at and no other.

## Out of scope

**What covers what.** The wash goes under the seal and both go under the help
plate, which is the order they are called in and which no test here reads. A
test for it would have to read the call order out of `draw`, and a test that
reads the source rather than the result is a test of the source.

**The rest of the 2D layer.** The plate, the map, the text and the cost
readout are all quads too, and several of them are held by tests of what they
say rather than of what reaches the frame: `aim::tests::every_line_of_text_sits_on_its_plate`
is the shape of that. Only the two full-frame washes are here, because for
those the colour is the entire effect and there was nothing else holding them
at all.
