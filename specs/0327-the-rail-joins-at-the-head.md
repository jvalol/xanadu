# 0327 The rail joins at the head

**Status:** implemented
**Date:** 2026-12-20

## Goal

Finish what spec 0326 started: make the deck's rail and the landing's
parapet one rail you can follow round the corner, and stop the road
being painted over the bar in front of it.

## What Jake asked for

2026-12-20, standing on the landing's south shoulder at three spans,
looking back up the deck: *getting closer to making sense, the rainbow
shows over the rail. the ramp to the platform is disconnected from it.*

Two faults in one frame, and they had nothing to do with each other.

## Why the rainbow showed over the rail

The deck and the kerb are both see-through, per spec 0292, so neither of
them writes depth. Inside one layer the engine draws meshes in the order
they were made, and the kerbs were made three hundred lines above the
deck with the rest of the building's furniture. The road is therefore
painted over the bar standing in front of it, which from outside the kerb
is a rainbow laid across the top of the rail and a dark band down its
near face.

This was true before spec 0324 put the pair on the engine's top rung and
is not something that rung changed; what changed is that Jake was
standing somewhere he could see it.

**The fix is the order the two meshes are made in**, so the kerbs are
made immediately after the deck and the soffit. Nothing between the two
places reads `self.kerbs`, and both are updated in place every frame
after that, so the ids and with them the order hold for the run.

## Why the platform read as disconnected

Spec 0326 painted the landing's parapet in the rail's colour, which was
needed and was not enough. The deck's kerb stops at `head.x` on the line
`KERB_BY` out from the middle of the road, 3.00; the landing's parapet
runs past it on the line `LANDING_WIDE * 0.5` out, 5.00. Between the two
was 1.66 m of open slab with nothing crossing it, so what you saw from
the ground was two bars of one colour running past each other. A ramp
that does not touch the platform.

**So the parapet turns the corner.** `bridge::landing_rail` holds the two
side runs and two returns: a piece `RAIL_THICK` deep across the head of
the landing, from the side run's inner face out to the kerb's own inner
face. That is what a bridge abutment does, and it is the one shape up
here nobody has to be told to read. Spec 0323's flare was this same join
attempted as a three metre sweep.

The returns stop at the side run rather than lapping it, and reach the
kerb's inner face exactly. Short of it is a notch in the plan at the
inside corner; past it is a stub out over the road.

## Behavior

**`bridge::landing_rail` is what wears the rail's colour**, and
`bridge::landing_stone` is the rest. `draw_the_landing` reads the two
lists rather than indexing one, because the far parapet is one piece
while the bridge is growing and two once there is a way through it: the
side runs move slot, and written as an index this painted half the
threshold in the rail's colour at six spans.

**`landing` is the two lists in order**, so everything that walks the
landing's colliders gets the returns for free.

**You still walk straight through.** The gap between the two returns is
the road's own width, since each reaches the kerb's inner face and no
further.

## Acceptance criteria

- the return meets the side run's inner face, reaches the kerb's inner
  face, and ends on the plane the kerb stops on, at every length —
  `bridge::tests::the_rail_turns_the_corner_without_a_gap`
- the two lists are a partition of the landing's own, and nothing on the
  west edge is ever painted as rail —
  `bridge::tests::the_landing_is_stone_or_rail_and_never_both`
- the way up the landing is still clear of the work —
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`
- and there is still no way off the side at the head —
  `gate::tests::the_watchman_is_looked_at_from_where_you_arrive`

Verified by hand: rendered at three spans from the standing place Jake
reported from, and from directly above the head. The rainbow stops at
the kerb's inner edge instead of crossing it, and the rail runs down the
deck, turns across the head and goes on along the platform in one piece.

## Out of scope

**A distance sort inside the layer**, which is the engine's spec 0152 and
would make the order a property of where you stand rather than of when a
mesh was made. Worth having and far wider than this.

**The ironwork.** The piers and iron of spec 0059 stand on the west
parapet only. Whether the side runs and the returns want balusters over
them is a question for when the landing is finished.
