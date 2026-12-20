# 0313 The head of the work looks like work

**Status:** implemented
**Date:** 2026-12-19

## Goal

Say why Bifröst stops, at the place it stops, without words.

## What Jake asked for

2026-12-19, off his own clip: *the top of the incomplete bridge is looking
better, could be improved a lot. a clue to why the bridge stops, and in
general something more detailed than just gray surfaces.*

Standing at the head and looking out, what was there was sky and a flat
grey slab. The landing, its kerb and its three parapets are the same stone
as the finished one, so the working end looked like a finished bridge that
somebody had cut short.

## Behavior

A gantry stands over the last laid stone: two posts, a beam across their
heads, and a jib reaching out past the west parapet.

A stone hangs off that jib on its fall, out over the drop, at the place the
next stone goes. **Stopped mid-lift and not set down.** A stone on the
landing is material; a stone in the air is a job somebody walked away from,
and it is the only thing up here that says the work stopped rather than
ended.

Five blocks are stacked against the north parapet, with daylight between
them. Each is grey stone with a painted course on the top, in the colour of
the band it will be. **The road, before it is road.** What is stacked here
is plainly the same rainbow you walked up, so the bridge stops because these
have not been laid and nothing has to say so in words.

**The colour is on the top and the block is stone.** A solid coloured cuboid
is a coloured cuboid; a grey stone with its face painted is a piece of this
road waiting to be laid.

The finished bridge has none of it. A crane left standing on a finished
span is a crane nobody came back for.

The posts and the stack are in `solid_parts` with the landing, so you walk
round them. The beam, the jib and the slung stone are over your head and go
in with them: a crane you can walk through at the bottom and not at the top
is worse than either.

## What was got wrong first

**The stack was laid along the way you arrive.** The landing is seven and a
half metres from the head to the west parapet, against three blocks of 2.6
and the gaps between them, so two of the five hung in the air off the east
end over a thousand metres of nothing. From the climb they read as two
coloured slabs floating beside the bridge, which is how it was found.

**The blocks glowed, and then they said nothing.** `spectrum` answers above
one, which is right for a rainbow and turns a stone block into a slab of
light. Scaling the whole spectrum by a fifth put the glow out and took the
hue with it, and Jake read that one off the landing at dawn: *these colored
blocks don't convey meaning.* They did not. `UNLAID_PAINT` is a ceiling now
rather than a multiplier, so each block keeps its own hue at full strength
and none of them lights itself.

That is two misses on one number in one afternoon, which is why the test
holds both ends of it and has a control at each.

**And the stack was five blocks always.** Jake, standing on the landing
with three spans up, 2026-12-20: *the blocks are intended as what's left?
what's accomplished on the trail? because i count five and i asked for 3
spans.* They were what is left, and they were `UNLAID: usize = 5`, so the
thing whose whole job is to say how much road is still to come said the
same number the whole way up and only went out at the end. Six stones on a
bridge with one span standing, five on the landing and one in the crane,
and five again with four spans up.

The stack holds what you have not earned, the crane what you have earned
and not laid, and the deck what is laid. Those three and the span nobody
paid for are `SPANS` at every stage, and nothing is in two places or
nowhere. Each block wears its own room's colour from `room_colour` rather
than a stop picked by its place in the stack, because which rooms are left
is a set and not a run: answer two of the five and the three that remain
can be any three of the colours.

**Which wants the trail and not just the reach**, so `unlaid` and the
`solid_*` chain under it carry both. They are two readings and not one
number said twice: `far` is where the deck has got to and animates over
the six seconds a span winds in, and the trail is the record. Spec 0119 is
why they differ, and it is exactly the case where one cannot stand in for
the other.

**The slung stone was never in the colliders.** The comment in
`solid_parts` said it was. It hangs 2.2 m over the landing and you walk
under it, so nothing was wrong except the reason written beside it, which
reads the same as a checked one once it is committed.

## Acceptance criteria

- A finished bridge carries no gantry, no slung stone and no blocks, at
  every reach. — `bridge::tests::the_finished_bridge_has_no_work_standing_on_it`
- The posts and the stack stand inside the landing's footprint and on its
  top. — `bridge::tests::the_work_stands_on_the_landing`
- The slung stone hangs past the west parapet and under its own jib. —
  `bridge::tests::the_slung_stone_hangs_out_over_the_drop`
- A block is the span it becomes: a stone, a strip of road floating clear of
  its top, and a kerb either side of that strip in the bridge's own
  proportion, no two blocks the same colour and no part of the paint over
  one. — `bridge::tests::an_unlaid_block_is_a_piece_of_the_road`
- Nothing of the work stands in the lane you walk up. —
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`
- Every span of the bridge is in exactly one of the three places, at every
  stage and with a span earned and not laid. —
  `bridge::tests::every_span_is_somewhere`

### Verified by hand

- Fly to the head of a part-built bridge and look at it from above and from
  the climb.
- Stand on the landing at three spans and count the blocks, which is what
  found this. — `./stand --spans 3`

## Out of scope

**The rainbow running out before the deck does**, so the colour is the
finished work and bare stone is laid but not yet painted. It would say the
same thing along the whole deck rather than only at the end, and it wants
the ribbon cut into two meshes with two textures, which is a bigger change
than this one.

**Scaffolding, spoil, a mason's lodge, a barrow.** Less is more: a crane
and a stack say the whole of it, and each further prop is one more thing
standing on a landing ten metres across.
