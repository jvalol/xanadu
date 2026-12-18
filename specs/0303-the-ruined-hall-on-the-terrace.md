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
12 metres before the rim. Those three are a least and not a figure: see
the setting-out below, which takes the hall down to the whole blocks
that fit inside them and gives the remainder back to the way round and
to the floor the stair arrives on. In a yard of 16.2 by 60.2 that
leaves 10.8 by 36.7 metres of hall, which is 34 courses by 116.

**What is left of each wall is a shape, not a measurement.** `left_of`
gives each side its stretches as shares of its own length with a height
each: the west wall low and gapped, the east carrying most of its height,
the north gable with the piece of its peak that is still up, the south
with the doorway in it. Written as shares, the ruin is the same ruin
whatever size the yard turns out to be, and each boundary between two
stretches is taken to the nearest course line when the run is built.
The doorway is the exception at `DOORWAY`, because a hole a body goes
through is its own requirement and this building's own doors are 0.95:
one `TILE`, which is 1.9 and twice the door, and six courses so that
centred in an even-numbered gable both jambs land on a course line.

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

**Sized in the wall's own courses.** Jake, of the first build: *the
blocks don't seem planned, so while most are normal sized some are
really thin.* They were rolled between a low and a high number on each
of three axes, which gives slabs, planks and dice, and a wall does not
fall into dice. `COURSE` is the course `carpet::stonework` lays, six to
`TILE` and so 0.317, and a block off this wall is one course high, two
or three or one course long, and either the wall's full thickness or
split down the bed. A course lying on its side is under `walk::STEP`'s
0.42, so the floor of the ruin is walked over rather than picked
through.

**Everything about the wall is in courses too**, which is the rest of
the same note: `WALL` is two courses thick, a post is two square and
three high, and every stretch's height is snapped to a course line when
the run is built. `left_of` still says how much is left in metres,
which is the right way to say it, but a wall is built in blocks, and
left unsnapped every top in the ruin stopped halfway up one.

**And the plan is in courses, which is the half that was missing.**
Jake, of the build with the stone sized and the heights snapped:
*there are still irregular shapes that make it seem like nobody
measured them or the layout plan when it was built.* The stone was in
courses by then and the hall holding it was not. The three insets are
clearances, and a clearance is a distance a body needs rather than a
length a mason lays, so taken straight they left the hall 11.15 by
37.15: 35.2 courses by 117.3. No wall of it was a whole number of
blocks long, and everything set out from a corner of it inherited the
remainder, which is the fault read from outside as nobody having
measured anything.

So `in_courses` cuts each span back to the courses that fit, and to an
even number of them between the two wall faces, since the posts stand
either side of the centre line and the door is centred in its gable:
an odd count puts both on the half course, which is a block sawn down
its length to make the setting-out come out. The leftover goes where it
was wanted anyway, half to each side of the way round and all of the
north end's to the stair's landing.

**The posts stand on bays.** They stood at 0.18, 0.38, 0.58 and 0.78 of
the hall's length, which is how you space four things evenly and says
nothing about a building: the gaps were a fifth of whatever the hall
turned out to be, so the roof they carried had no bay in it and the end
bays were half the size of the middle ones. `BAY` is two tiles of the
wall's own picture, twelve courses and 3.8 metres, and the row is laid
out from the centre line at half a bay and carries on while there is
room, so the spacing is the bay, the count is however many bays the
hall turns out to be long, and the row is symmetric about the middle.
Sixteen stumps in the hall as it stands, against eight.

Across, `AISLE` puts them eight courses in from each inner face, which
leaves 2.22 metres clear between wall and post against the 1.05 the
skill asks for, and the nave at fourteen courses: a nave narrower than
its aisles is a corridor with a corridor each side of it. The row stops
while a post still has that same clearance from the gable, which is why
the end bay is the long one.

**And weathered.** Jake again: *there isn't any crumbling, blocks like
this aged by centuries get weathered and fall apart a bit.* Every loose
stone is drawn by `chipped` rather than `boxed`: the same six faces,
each corner pulled in by its own share of the stone's size, so no two
faces are parallel and the normals come off the corners as they end up.
A share and not a length, or a chip the size of a fist is rounded away
to nothing. The pull is squared, so most
corners are barely touched and one or two are knocked right off: an
even roll takes the same bite out of all eight, which reads as a stone
carved that way rather than one that has lost pieces.

With them the chips, which is the other half of what Jake asked for:
*there should be chips off the blocks, and pilings of them on the
ground and on the lower blocks.* `CHIPS_EACH` to a fallen block, heaped
on one side of it rather than ringed round it, since whatever knocked
the corner off threw it one way, and one in three of them on the block
itself. Along the foot of everything still standing at
`CHIPS_A_METRE`, which is the wall shedding where it stands. And on the
head of the wall, on the crest stones themselves, because a course
coming apart drops its pieces on the course under it before anything
reaches the floor.

The standing wall is not weathered this way. It wears
`carpet::stonework`, which has its own joints and wear painted in, and a
face of it is a flat surface you walk past; a stone on the ground is
looked at from a metre.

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

**Drawn at the stone's own size.** `carpet::stone_box` lays six faces a
box with the UVs counted in metres over `STONE_TILE` 1.9, which is six
courses of `carpet::stonework` to the tile. It sits beside that picture
rather than in this hall, because how big the stone is drawn is a fact
about the picture: Asgard's wall is laid in the same course off the same
one, and a copy of the number here would be two lists of it. A scaled cube would carry those six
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

**And it grows up out of the ground**, which it had not been doing.
Jake, off a screenshot: *the moss seems to start from above the
ground.* `mossed` draws its thick foot at v nought and gives out
upward in clumps, and `room::laid_on` is asked for one thing only,
that the quad's face look the way the wall does; which way the roll
leaves v pointing is whatever falls out of the turn it picks, and it
picks differently on opposite walls. So two faces of any room had the
moss the right way up and two had it hanging from the top of the strip
with bare wall underneath, in this garden since the moss was written.
A half turn would have righted two and turned over two, which is the
tell that the fault is not a sign: nothing was asking for the roll at
all. `garden::moss_on` builds the turn out of both of the things the
moss wants, the face at `looks` and the picture's foot at the ground,
and the third axis follows. `laid_on` is left alone, being the
plaster's and the tiling's and the pool lining's as well, where the
picture tiles and which way up it goes cannot be seen.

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
the fall is `VINE_ALONG` across at most however long the wall is.
Every face green is a hedge with a door in it.

**Narrower and thicker**, which is the other half of the same thought.
Jake: *vines or ivy could be more impressive.* Eight runners over 3.4
metres stand 0.43 apart and a leaf is 0.125 across, so no leaf could
reach its neighbour and what hung there was eight separate strings of
them with bare stone between: ivy is read by the mat, and a mat is
leaves touching. Fourteen over 2.3 is 0.16 apart, a leaf's own width,
so they close up sideways and the patch is a column of green rather
than a veil drawn over the whole face. The argument for the smaller
patch is the crest's: what says a wall has stood a long time is one
part of it gone over and the stone beside it bare.

With four leaves to a piece of stem rather than three, and each
sitting up to `LEAF_ASIDE` 0.085 off the stem's own line rather than
0.06. Three on a piece 0.26 long left a leaf every 0.09 against a leaf
0.125 across, all of them within 0.06 of the line, so the stem ran
down the middle of them as a bare stick. A creeper does not show its
stem; what you see is the leaves and the stem is under them.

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
- Every loose stone is one course high and a whole number of courses
  long. — `ruin::tests::every_stone_came_off_this_wall`
- Measured from the hall's south-west corner, no face of a wall, a post
  or a crest stone falls between two courses. —
  `ruin::tests::it_is_set_out_in_courses`
- Each row of posts is one bay between neighbours and centred on the
  hall. — `ruin::tests::the_posts_stand_on_the_bays`
- The hall is not counted as spec 0133's colonnade. —
  `tests::neither_place_can_see_the_other`
- The moss picture's foot points at the ground on all four walls, and
  its face still looks the way the wall does. —
  `garden::tests::the_moss_grows_up_from_the_ground`

### Verified by hand

- It reads as a ruin and not as a wall. — stand at the north rim and
  look down the hall:
  `./stand --pose -10.7,1.6,78,1.7,0,-4,233.6`
- The creeper reads as a plant and not as a sticker. — stand against
  the wall it is on:
  `./stand --pose -3.0,0,48,1.7,270,8,233.6`
- The moss starts at the ground on every wall. — stand at the foot of
  one: `./stand --pose -17.9,0,50,0.7,90,-16,233.6`

## Out of scope

Green on the fallen stone. What is on the ground is the moss at the
foot of the walls it came off, and a block out in the middle of the
floor is bare. Every one of them carrying its own patch is a cost per
block on a count that is meant to be able to grow.

Anything inside the hall but the post stumps. What a hall this size had
in it is a question with an answer, and the answer is not four benches
drawn to fill a floor.
