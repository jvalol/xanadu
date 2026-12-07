# 0155 A backdrop that is a ball

**Status:** implemented
**Date:** 2026-12-02

## Goal

On a round world the backdrop is a plain sphere, with no holes in it from
anywhere you can get to.

## Why there is anything to fix

Spec 0152 found a hole in `sky::dome_mesh` and took the square off its rim,
which closed that one. From twenty-five kilometres up over a world 213
kilometres round there is another, in a different place. Jake: *there's
another black glitch.*

**What it is, by elimination.** Each of these was switched off and looked at:
the moon, the sun's own disc, the trees, the horizon's hills. Then every mesh
in the frame was painted a colour of its own by its id, and the blob stayed
black, which says it is not an instance run at all. The backdrop is the only
thing the engine draws outside that path, and switching it off takes the blob
with it.

Not the wash: a flat white picture leaves it unchanged. Not the apex's texture
coordinates, where `MeshData::surface` closes the top with a ring of vertices
in one place whose `u` still spans the picture: collapsing them changed
nothing. And with the backdrop off the sky is black everywhere, so it is a
hole and not a dark patch.

## Behavior

**The round world's backdrop is `MeshData::sphere`, two sided.** The garden's
dome exists to cover a square garden from inside a building, and it carries a
square rim, a skirt, an ellipsoid's proportions and a fan of coincident
vertices at each pole for that job. A ball has none of those requirements and
every one of them is somewhere a hole can be.

**Two sided, because a sphere is wound to be seen from outside.** Drawn as it
comes, the first build showed a sky that was black everywhere: every triangle
of it was facing away.

**The flat world keeps the dome**, with its own reasons, its own tests and its
own creases. Spec 0152's branch inside `dome_mesh` is gone again, because
nothing on a ball reads that mesh now.

## Acceptance criteria

- Nothing of the sky is inside the
  building. — held by nothing since spec 0195. The dome it was asked of is
  gone; the backdrop is a sphere the engine sizes to the far plane.
- You can see as far as the
  sky. — held by nothing since spec 0195.
  `moon::tests::the_far_plane_reaches_the_moon` and
  `moon::tests::the_camera_sees_past_the_star_box` are what ask it now.

### Verified by hand

- **`--radius 213451` from 25 kilometres up**, which is where the hole was.
- **The garden from forty metres**, where the sky is the sky.

## Out of scope

**Why the dome had a hole there.** It was proven to be the dome and the dome
is gone from that world, which is a cure and not an explanation. Four
candidates inside it were ruled out and the fifth was never found.

**The wash's own mapping.** A sphere's `v` runs from its north pole and the
dome's ran from under its rim, so the sky's gradient is read differently on
the ball now. It looks right from the garden and from height; whether it is
the gradient Jake wants is his call.
