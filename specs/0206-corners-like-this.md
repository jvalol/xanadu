# 0206 Corners like this

**Status:** superseded in part by [0219](0219-sink-the-tub.md)
**Date:** 2026-12-08

## Goal

The hot tub is turned at its corners, with a tiled course round it, a
border on its steps and a handrail at the way in.

## Why there is anything to fix

Jake, 2026-12-08, with a photograph of a hot tub from outside: *corners
like this*, and then *the hand rail and bordered steps too*. The picture
is taken over the rim and what fills the foreground is the corner: swept
round on a radius most of the way from the middle of one side to the
middle of the next, with a course of tile under the cap and a stainless
rail arcing out of the water, over the rim and down to the deck.

What the arcade had was a crate. Four right angles, eighteen metres on a
side, no course and nothing to hold.

## Behavior

**The corners are turned, and turned on both sides.** `spa::TUB_ROUND` is
4.2 m against a half width of nine. Everything the tub is made of is cut
back to the straight run and the turn carries it round: the staves, the
cap over them, the base under the water, the seat inside, the tiled course
and the foam. Each was its own square and each could be missed on its own,
so the test reads every box the room builds there rather than the ones
that were remembered.

**What you see there is a sweep and what stops you is a stack.** The room
is built of boxes and a curve is not one, so `spa::corners_mesh` draws the
wall, inside and out, with a cap over it, and `spa::corner_boxes` holds a
body off it. Eight boxes to a quarter turn lets you a centimetre into the
wall at worst, which is under the skin of a body, and both read the same
`spa::turned_ring` so the seat and the wall cannot come apart.

**The course rings the tub at one height**, laid on four straight runs as
boxes and on four turns as a mesh, which is two places saying one number
and so the thing the test is for.

**Each step carries a nose**, which is the border: a step without one is a
slab, and what a border does is say where the tread ends while you are
looking down at it.

**Two handrails stand at the way in**, one each side, each a tube swept
along `spa::rail_along`: a short post, a half turn over, and down into the
water. They are solid, because a rail you walk through is not one, and the
boxes that make them so are sampled off the same path the mesh is.

**The foam banks against the wall and stops at it.** A blown tub rings
itself: the water has nowhere further to go at the edge, so the crust is
thickest there and thinnest out in the middle. Both halves read
`spa::inside_tub`, which is the one place the footprint is written down.

## Acceptance criteria

- ~~The tub is turned at its corners, inside and out, where a square base is not.~~ Spec 0219 sank the tub and squared it, with Jake's word that the turn is deferred rather than dropped. The test went with the geometry.
- A handrail starts on the deck clear of the steps and lands in the water, and there are two of them — `spa::tests::a_handrail_starts_on_the_deck_and_lands_in_the_water`
- The course rings the tub at one height — `spa::tests::the_border_rings_the_tub_at_one_height_and_stands_on_the_floor`, renamed by spec 0219 when the course became a border laid on the floor and the turns it also had to ring stopped existing
- You can still get into the tub, past the rails now standing in front of its steps — `spa::tests::you_can_climb_into_the_tub`, which spec 0008 wrote and which this spec had to keep passing

## Out of scope

**The light in the baths**, which is the loudest thing in every picture
taken for this spec. The tub's shell, its course and both rails read as
black silhouettes, so none of this can be judged on colour yet. That call
is Jake's and it is older than this spec.

**A rail you can climb.** It is solid, so it stops you; it is not a thing
the walk knows to pull you up by.

**The pool**, which has its own steps and no rail, and is not what the
photograph was of.
