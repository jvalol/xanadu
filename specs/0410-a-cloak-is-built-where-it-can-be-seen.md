# 0410 A cloak is built where it can be seen

**Status:** implemented
**Date:** 2026-12-31

## Goal

The cellar does not pay for cloth three kilometres away.

## Behavior

Jake, 2026-12-31, on the frame readout: *find what the 21.8 ms is.*

It was the cloaks. The building's frame cost 31 milliseconds at the
hall and 27 in the cellar, and the three jobs the plate names came to
nine of it. The other 22 sat in `before_frame`, which is outside all
three and so had no column at all, and inside that in one block: the
four cloaks, rebuilt point by point every frame.

`MeshData::surface` asks the closure for each point five times, four
of them to difference a normal, so 49 by 15 points over four cloaks
is **14,700 calls to `cloak_worn` a frame**, three quarters of each
in `cloak_round`. The same `surface` with a trivial closure takes
three microseconds. The upload of all four takes 0.38 milliseconds.
It is the cloth and nothing else.

And it ran wherever you were standing. The wearers are the steading's
three and the watchman on the bridge, and from anywhere in the arcade
they are three kilometres off and behind a hill.

**So a cloak is only built for somebody near enough to read it.**
Each wearer's place in the world is worked out where the cloth is,
the same way the draw works it out, and the cloth is skipped for any
of them further off than `CLOAK_READS`. A skipped cloak keeps the
shape it was last given, which is still carried and turned with the
figure wearing it: what freezes is the fold pattern, not the place.

The distance is measured off the drift rather than off the mesh.
What freezing a cloak costs is how far a point of it would have
moved, and between a still cloak and one the wind and a raised arm
have hold of that is 238 millimetres. A frame at the engine's 60
degree `fov_y` is `2·d·tan(30°)` tall, so at 120 metres that drift is
a 583rd of the frame: under two pixels on a frame a thousand lines
tall, where the whole figure is twenty-five.

**The first frame builds all four whatever the distance.** A cloak
starts as `cloak_point`, the flat shape the cloth is cut to, three
and a half metres round where a worn one is half that. Skipping the
build for somebody too far off to read it is right once they have a
cloak on and wrong before, since the steading is in sight from the
field at three kilometres and the four of them would stand there in
the cut shape until somebody walked up the bridge. One frame of the
old cost, once, buys that. It is also what keeps the one-frame
picture harness honest: that harness prepares the frame before it
poses the camera, so without this it drew the einherjar in his cut
cloth.

**120 and not 60, so the bridge head keeps its cloth.** Nothing in
this building stands between fifteen metres and three kilometres of a
cloak except the bridge itself, so the number only decides one place:
the head of the climb, where the watchman is a hundred metres off and
is the thing you are looking at. At 60 he lost his cloth there, and a
render with it frozen and one without differ by 25 pixels of a
million and a half, which is nothing you could see but is also
nothing worth taking.

## Consequences

Measured over 20 seconds of warm frames with `--cost`:

| at | work before | work after |
| --- | --- | --- |
| cellar | 26.9 ms | **5.5 ms** |
| chess | 27.3 ms | **6.0 ms** |
| valhalla-hall | 31.0 ms | 31.0 ms |
| bridge head | 28.0 ms | 28.4 ms |

The two that did not move are the two where you can see a cloak, which
is the whole of the rule. What is left of the cost there is the other
two levers this measurement turned up and this spec does not take:
the five calls a point that `MeshData::surface` makes for its
normals, and `cloak_round` itself.

## Acceptance criteria

- A cloak left unbuilt at `CLOAK_READS` is under two pixels out of
  where it would have been, and not ten times under. —
  `people::tests::a_frozen_cloak_drifts_less_than_two_pixels`
- Every cloak is built from inside the hall, and none of them from
  the cellar, the nook, the baths or the garden. —
  `tests::a_cloak_is_only_built_where_it_can_be_seen`
- And the einherjar is still wearing his, drawn close, from a harness
  that poses after it prepares the frame. —
  `tests::the_einherjar_is_drawn_close`
