# 0303 The ruined hall on the terrace

**Status:** implemented
**Date:** 2026-12-18

## Goal

Give the rock's north stair somewhere to arrive. Jake, flying over it:
*there should be some reason for these steps, maybe some kind of ancient
ruins or a castle could fit.* Spec 0302 filled the pad's empty quarter
with a floor sixty metres long, which answered what you stand on and not
why you would climb to it.

## Behavior

A roofless hall stands in that quarter: four walls with most of their
height gone, the stumps of the posts that carried the roof, loose stone
along what is left of the crests, and the stone that came off the walls
lying at their feet. You walk up the rock's courses onto open floor and
it is in front of you.

**A hall and not a keep.** This world has Bifröst at one end and
Valhalla at the other. A crenellated tower belongs to a different story,
and a long hall with a door in its gable is the building this building
is already a descendant of.

**Placed by what is round it rather than by coordinates.** The yard is
read off the garden's north face, the far room's west wall, the field's
own line and the pad's north rim, so a hall written here cannot stand
still while the terrace under it moves. Inside that yard the hall keeps
`ROUND` 2.5 metres clear on each long side, stands
`BEHIND_THE_GARDEN` 11 metres off the garden's wall and stops `SHORT`
12 metres before the rim, which is 11.2 by 37.2 metres of hall in a yard
of 16.2 by 60.2.

**What is left of each wall is a shape, not a measurement.** `left_of`
gives each side its stretches as shares of its own length with a height
each: the west wall low and gapped, the east carrying most of its height,
the north gable with the piece of its peak that is still up, the south
with the doorway in it. Written as shares, the ruin is the same ruin
whatever size the yard turns out to be. The doorway is the exception at
`DOORWAY` 1.5 metres, because a hole a body goes through is its own
requirement and this building's own doors are 0.95.

**The crest is what says ruin.** The first build drew each stretch as a
box, and a box's top is a straight line a hundred blocks long: what
stood in the yard was a breeze block wall at four heights. A course of
loose stones along the top, a quarter of them missing and none of them
the same height, is the whole of the difference.

**The stone on the ground is stone off the walls.** Each stretch drops
what it is missing, `(STOOD - high)` over its own area at one block to
three square metres, capped so a wall that has gone leaves a heap rather
than a pavement. Written the other way round, as a scatter, the heap
ends up where nothing fell and the wall that lost twelve courses has a
clean foot. It falls both ways off the wall and further in than out,
since the way round the outside is 2.5 metres and the floor inside is
nine: the first build threw one width both ways and put stone through
the yard's own walls.

Every loose block is `BLOCK` 0.38 tall, which is under `walk::STEP`, so
the floor of the ruin is walked over rather than picked through.

**And every loose stone asks what is already there.** Jake, off a clip:
*the blocks in the ruins seem to overlap each other towards the end.*
Each stone was placed by a roll alone, so stone fell through the wall it
came off, a heap was one block standing in the next, and at a corner,
where two runs stand in the same stone, the shorter one's crest was
buried in the taller one's wall. A block is now offered up to `TRIES`
places and left out if it finds none: a heap one block short is still a
heap.

The question is asked of the room a block takes **once it is turned**,
which is a square of its length plus its breadth. Asked of the box it is
drawn in, two blocks whose boxes merely touch still go through each
other, since both are spun about their middles.

**Drawn at the stone's own size.** `boxed` lays six faces a box with the
UVs counted in metres over `TILE` 1.9, which is six courses of
`carpet::stonework` to the tile. A scaled cube would carry those six
courses stretched over whatever the face is, which is the fault this
building has made in four rooms. The tone is `aim::RUIN_SHADE`, the
shaded one of the pair the colonnade through the glass is cut from.

**What grows on it.** Jake, in the same breath as the ground on
2026-12-18: *grass, moss, vines on the walls.* Moss at the foot of
every face, inside and out, and creeper hanging off the faces tall
enough to have been climbed.

The moss is the garden's, read from `garden::MOSS_UP` and its
neighbours and drawn with `garden::mossed`. How far damp comes up a
wall and how far it creeps over the ground are facts about moss rather
than about that garden, so there is one account of them. What is the
ruin's own is where its walls are.

The creeper is not the garden's, which has none, and it is not a
picture either. Jake, standing against the first build: *the vines need
improving, they look cheap.* That build was a cut-out hung on the wall
like the moss, and a picture of leaves is flat from every angle, lit as
one flat surface, and its leaves are all the same leaf because they are
the same pixels. `ruin::climbed` is a stem walked down the wall in
pieces and a leaf at a time, each leaf a quad with its own size, angle,
tilt and colour, standing off the stone far enough to cast into its
neighbours. That is what the eye reads as foliage.

A runner turns back when it reaches the end of its own stretch, and
stops above the moss, the foot of a wall being the moss's.

The leaf is a heart and not an ellipse: the first build drew buttons on
a string, and the outline with its two lobes and its point is the one
thing that says ivy before anything else does. The picture is grey, so
what it carries is the shape, the veins and the darker rim, and the
colour is the instance's.

**Out of `aim::LEAF_CROWN` and scaled.** The trees round this ruin are
painted from that list, and a creeper with a green of its own is the
one plant in the frame in a different season. Three of its five greens,
since two are the near-yellow of a whole tree catching the sun and one
leaf of that at arm's length has turned. And every entry scaled: the
greens at `IN_SHADE` 0.58, because a leaf on the shaded side of a wall
is darker than the same leaf at the top of a tree, and the turned ones
at `CLOSE_UP` 0.21, because they are written 2.80 and 2.60 on the red
channel for a crown against the sky and anything over about a quarter
leaves the red past one, which is a traffic light hanging on a wall.
One leaf in twenty is turned.

A patch and not a coat: a face takes a fall of runners on a roll, and
the fall is `VINE_ALONG` 3.4 metres across at most however long the
wall is. Every face green is a hedge with a door in it.

**Its own tone, `aim::WEATHERED`.** The first draw wore
`aim::RUIN_SHADE`, which is the colonnade's shadowed stone across the
water, and `tests::neither_place_can_see_the_other` tells the two
places apart by what their stone is wearing: one constant for both put
this hall in the colonnade's count and failed that test. The two are
near each other by coincidence and answer different questions.

## Acceptance criteria

- Nothing of it floats: every piece is on the terrace or on the wall it
  came off. — `ruin::tests::nothing_of_it_hangs_off_the_floor`
- Nothing of it is in the building. —
  `ruin::tests::it_keeps_off_the_building`
- There are two ways in, the door and the gap in the west wall. —
  `ruin::tests::there_are_two_ways_into_it`
- The stretch that fell dropped more stone than the stretch beside it
  that is still standing. —
  `ruin::tests::the_wall_that_lost_the_most_dropped_the_most`
- Every piece of moss, every stem and every leaf is on a wall that is
  there, and nothing of the creeper hangs down into the moss. —
  `ruin::tests::what_grows_on_it_grows_on_stone`
- Some of the faces tall enough to be climbed are, and not all of
  them. — `ruin::tests::the_creeper_is_a_patch_and_not_a_coat`
- No loose stone stands in a wall, a post, or another loose stone. —
  `ruin::tests::no_stone_of_it_stands_in_another`
- The hall is not counted as spec 0133's colonnade. —
  `tests::neither_place_can_see_the_other`

### Verified by hand

- It reads as a ruin and not as a wall. — stand at the north rim and
  look down the hall:
  `./stand --pose -10.7,1.6,78,1.7,0,-4,233.6`
- The creeper reads as a plant and not as a sticker. — stand against
  the wall it is on:
  `./stand --pose -8.6,1.4,59.4,1.7,90,-10,233.6`

## Out of scope

Green on the fallen stone. What is on the ground is the moss at the
foot of the walls it came off, and a block out in the middle of the
floor is bare. Every one of them carrying its own patch is a cost per
block on a count that is meant to be able to grow.

Anything inside the hall but the post stumps. What a hall this size had
in it is a question with an answer, and the answer is not four benches
drawn to fill a floor.
