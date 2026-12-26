# 0353 The crane up close

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, 2026-12-25, standing under it: *the gantry needs a lot of styling
improvements.*

## What was wrong

Four boxes in one brown. Two posts, a beam and a jib, every one of them
`WORK_TIMBER`, every corner square, nothing between them.

The reason is written into `gantry`'s own doc and was a good one when it was
written: *"a gantry says crane just as plainly and is read from a thousand
metres away as a shape, which is the only distance most players will ever see
it from."* Spec 0314 ended that on 2026-12-21 by making the crane the thing
you go up and work. From four metres the shape is not the point and the parts
are, and there were none: nothing carrying the beam, nothing to explain how
the stone got off the deck, nothing to turn, and a fall that began at a
timber and ended in a box.

The jib made it worse by accident. It crosses the beam and ran a
half-thickness proud of it, so from the landing a cube sat on the beam for no
reason anybody could see.

## Behavior

**Knee braces at both posts.** Set at forty-five degrees, `BRACE_REACH` down
the post and the same along the beam, so the two reaches are one number. This
is the member that says the frame carries a load, and it is read from further
off than any of the ironwork.

**A mast over the jib's root, with a stay down to its tip.** What the stray
cube wanted to be. The stay is iron, the mast is timber, and between them the
jib's end is held by something.

**A windlass beside the lane.** A drum on a crank, through the south post, so
the rope has somewhere to come from. **Beside and not across**: spec 0313
keeps the way up the landing clear between the posts because that is how you
arrive, and a drum on the centre line is a bar at waist height across the one
path up here.

**The rope runs drum to sheave to stone.** A sheave at the jib's tip, where
the fall turns. Before this the fall started at a timber, which is a line
drawn on the picture rather than a rope.

**Pads under the posts**, because a timber does not grow out of stone.

**Iron is nearly black.** One new colour, `WORK_IRON`. The landing is grey
stone and the timber is oak; iron at any lighter value is read as one more
timber, which is the whole of what it must not be.

**One list and not a frame plus a set of fittings.** `crane` gives the
members and `gantry` is that boxed, so what you point at, what you walk into
and what is drawn cannot come apart. A leaned member is boxed square to the
bridge: the box round a brace fills a corner nobody can reach, four metres up,
which costs nothing.

**Every member but the rope.** A rope is not a thing you bump into, and it is
the one member whose box is nothing like itself: the fall runs from the drum
at waist height to the sheave five metres up and four along, so the box round
it is a room-sized solid lying across the lane with nothing visible in it.

## Acceptance criteria

- A member set at a lean is boxed square to the bridge, and its length and
  its lean both come off its two ends.
  `bridge::tests::a_leaned_member_is_boxed_square_to_the_bridge`
- Nothing of the crane stands in the lane you walk up, to the height of a
  body rather than of a step.
  `bridge::tests::nothing_of_the_crane_stands_in_the_lane_you_walk_up`
- The lane is still clear of anything you would trip over, which is the
  question spec 0313 asked.
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`
- The crane still answers to a hand from where it is worth looking at, and
  not from further. `bridge::tests::the_crane_carries_to_where_it_is_worth_looking_at`
- It is still gone from a finished bridge.
  `bridge::tests::the_finished_bridge_has_no_work_standing_on_it`
- The walk that works the crane on its way to Heimdall still gets there,
  which is the test that walks between the posts.
  `tests::the_trail_walks_itself_to_heimdall`

## What this does not do

**The timber has no grain.** Every member is one flat colour, because
`push_plain` is what the landing draws with, and an oak baulk a metre from
your eye wants a texture. That is the next thing anybody will say about it.

**The stone is still a box**, with no strop and no hook under the sheave.

**The silhouette from the village is reasoned rather than measured.** The
posts, beam and jib are the same boxes they were, so the outline from a
thousand metres is the old one with a mast and two braces added. At the reach
this was photographed from, the head is three hundred metres up and out of
the village shot entirely.
