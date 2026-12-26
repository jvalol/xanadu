# 0354 The timber is figured

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, off the list of what spec 0353 left undone: *give the timber some
grain.*

## What was wrong

Every member of the crane was one flat colour. Spec 0353 wrote the reason
down rather than fixing it: the landing draws with `push_plain`, which takes
a mesh and a colour and no picture, so an oak baulk a metre from your eye was
a brown shape with the shading all there was to read it by.

The boards were already cut. `carpet::grained` has made five flat-sawn
figures since spec 0068 and the cellar's panelling, the cabins' furniture and
the steading's boards all stand on them; the crane was the one timber in the
building drawn without one.

## Behavior

**One of the five cut boards, picked by where the member stands**, which is
`Arcade::board` and what every other piece of furniture in this building
already does. Every piece off the same picture is every piece out of the same
tree in the same place, which no joinery ever is.

**The timber only.** Iron and rope are not sawn, and the drum, the sheave,
the stay and the crank keep `push_plain`.

**Every timber's length is on its own `y`.** This is the half of the change
that is not a one-line swap. A cube's face runs its `u` along the face's own
horizontal and its `v` down it, and a board's length is baked on `v`, so a
member whose length lies on its `x` or its `z` comes out with the grain
running across it. The beam and the jib were boxed along the axis they lie on
and are laid with `run` now, leaned into place, so one board does for every
member and the figure always runs the way the timber does.

A pad under a post is as wide as it is deep, so no one axis is its length and
which way its figure runs is nobody's question. The rule lets it through
rather than carving it out.

## Acceptance criteria

- Every timber of the crane is cut with its length on its own `y`.
  `bridge::tests::the_grain_runs_along_every_timber`
- The crane is still boxed the same way, so what you point at and walk into
  has not moved: `bridge::tests::nothing_of_the_crane_stands_in_the_lane_you_walk_up`,
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`,
  `bridge::tests::the_crane_carries_to_where_it_is_worth_looking_at`

## What this does not do

**The figure is stretched along the long members.** A cut board is 128 by 384
and a post is half a metre by five and a half, so the picture is pulled about
three and a half times along its length. Across the member it is 256 pixels
to the metre, which is where the detail you stand next to is. Flat-sawn
figure on a long straight baulk runs nearly parallel for metres anyway, so
what the stretch costs is the ring spacing rather than the look of it.

**The end faces take the board's figure and not end grain.** The top of a
post shows the same picture as its sides. Every other piece of furniture in
this building has done that since spec 0068.
