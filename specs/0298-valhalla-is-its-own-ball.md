# 0298 Valhalla is its own ball

**Status:** implemented
**Date:** 2026-12-15

## Goal

Jake, after a clip of the steading came back wrong a third time: *maybe a
solution could be a bit of a redesign, make valhalla its own sphere,
planet, far above the world below but self consistent. brainstorm idea*,
and then, having seen the drawing-only half: *keep going on making vahalla
a globe, it might not work but what's there isn't ideal either*.

## Behavior

**A ball of a hundred and sixty metres, carried on the big one.**

`valhalla::BALL` is the radius. `crown` is the one point that does not
move, and it is the bridge's landing: the bridge arrives flat and level
there whatever this ball does, so the landing is where the two agree.
`core` is `BALL` below the crown, `domed` maps the flat plan onto the
little ball the way `world::placed` maps it onto the big one, and
`leaning` is the turn that goes with it. All four are flat; `rides` and
`rides_from` are what put the result on the big world, through
`bridge::rides_on_top`, which has not changed.

`world::onto` and `world::off` are `placed` and `flattened` with the
radius handed in, and `world::ball_mesh` is `ground_mesh` the same way.
Three functions generalised rather than copied, because two spheres
written out twice is the fault this building keeps finding.

**A building is rigid and the ground under it is not.**

That is the whole of `rides_from`. Bend each of a building's boxes about
its own middle and the building stops being one thing: the hall is twenty
four metres across, so tangent at its middle its ends fly 0.90 of a metre
and its posts float by the same amount. So a building takes one point,
sits tangent there, and everything in it keeps the place it always had
relative to that point. `sits` is that point, the building's middle, and
`rides_built` sinks the piece by `set_into` on its way through, which is
two thirds of what the ends would otherwise fly by, so the shell straddles
rather than perches.

**Two thirds and not half, because the ends are where the door is.**
Half is the even straddle and it leaves the gable 0.45 proud, which with
the floor's own depth is a rise of 0.509 into the hall against a
`walk::STEP` of 0.42. `the_hall_is_a_way_in_and_a_way_out` walks straight
at the door from three metres out and got in on the margin a run-up buys;
Jake came down off the bridge and shuffled in front of the same door for
sixteen seconds. Jake, 2026-12-16: *getting in is hard now.* At two thirds
the rise is 0.361 and the hall is 0.15 deeper in its ground at the middle,
which on a wall 3.4 metres to the eaves is nothing to look at.

A doorstep was the other way and cost more than it was worth. Raised in
the opening, the threshold's own stone reads right where the hall is
placed and is a lump in the floor plan, since there the stone and the
boards are in one frame: the people walking the hall stepped into it and
`nobody_walks_through_a_wall` said so. Laid outside the opening instead,
it is a step the same people press into and cannot climb. The rise itself
was the thing to change, and `the_way_in_is_a_step_you_can_take` holds it
as arithmetic rather than as one more walk, because a walk is one
approach and the rise is the same number at every radius.

**The bed goes on the piece and not on the anchor.**

It went on the anchor first, and that does nothing at all. `rides_from`
measures the piece from the anchor it is handed and leans the offset, so
an anchor dropped by the bed has the same drop added straight back: the
hall touched the ball at its middle and flew the whole 0.90 at both ends,
and from eight metres off you could see daylight under the wall. Jake,
2026-12-15: *the building/houses don't lay on the curve.* Nothing in the
suite noticed, because every test read the building against itself.
`a_building_straddles_its_ground` is what holds it now, and its control is
the middle: perched, a building reads nought there.

**One frame, bedded, for the whole hall.**

The walls, the roof, the rafters, the gable faces, the painted night, the
floor and everything standing on it are all bedded by `set_into` and
ridden from the hall's own point. What that leaves is a gap under the
wall at the hall's ends, which `sill` fills.

It was two frames, because the floor followed the ball and the building
did not: the posts, the ties, the benches, the high seat and the fire
rode from the hall's point with no bed in them so they would meet a floor
that curved. With the floor the hall's own, the two frames differ by
`set_into`, and that is half a metre of daylight under every bench. The
numbers Jake saw: posts floating 0.30 at the gables and sunk 0.39 at the
middle, the high seat floating 0.30, the benches sunk 0.37, the fire
0.45. Jake, 2026-12-16: *fixtures in the building still seem to float.*

`solid_anchored` carries the bed beside the anchor rather than sinking
the box itself, because `solid_flat` reads the same list as a floor plan
and a plan knows nothing about beds: sunk there, the hall's floor is a
pit half a metre inside its own doorway and
`room::tests::no_room_lets_you_in_and_not_out` says so.

**A sill is what is under a stave wall anyway.**

Not a patch: the levelling course is the piece of a timber building that
takes the ground's unevenness, and this one is laid in stones that each
ride their own spot, rising to the wall's own foot. Thickest at the ends,
gone by the middle where the ground has already covered the wall. Each
stone takes the greater of its corners so the course never leaves
daylight under the wall, and where it stands proud of the foot it reads as
the plinth it is. It is a collider as well as a mesh, because the gap it
fills is 0.45 and `walk::STEP` is 0.42: without it you step up under the
wall and out the other side.

**And it runs under the doorway, flat.**

The course was laid under the walls that reach the floor, which of the
hall's six boxes drops exactly one: the lintel over the door. So it broke
where the way in is, and that is the one stretch of the wall a body walks
across. The hall stood with daylight under its door and the floor's edge
hanging over it. Jake, 2026-12-16: *the hall's floor floats above the
ground.* A sill runs under a wall and a doorway is a hole in the wall,
not a hole in the ground.

That one stone stops at the floor rather than at the foot plus what the
wall stands proud. Everywhere else the proud part is the plinth the look
wants; at the gable it is 0.43, and across a way in it would be a step
past `walk::STEP` and a door nobody can walk through.

`SILL_OUT` also grew a course at the ends of a run and not only across
its face, which at a corner is the next wall's own course and at the
doorway was 0.3 of plinth standing 0.43 high inside each jamb: the well's
fault of the same morning, a dead end down each side of a way through. A
run of wall has a length and a thickness and the course grows across the
thickness only. A house is one box standing for a whole outline, which
has neither, so that one still grows all round; the steading's picture is
what said so.

The ground is the opposite and wants each piece on its own, which is what
makes it a curve rather than a lid. That is `rides`, where the anchor is
the thing itself, and `ground_tiles` is what gives it pieces to use.

**The hall's floor is laid to the hall.**

It was laid to the ground, which was the one exception and was a door: the
fly at the gable plus the hall's own step was a threshold the walk could
not climb, measured at a radius of a hundred and sixty as 0.46 against a
`walk::STEP` of 0.42, and you got to the door and stopped. Bedded with the
walls it is 0.51 there and the walk takes it, because the sill's own
course stands in the doorway and the ground outside has risen to meet it.
`valhalla::tests::the_hall_is_a_way_in_and_a_way_out` and
`valhalla::tests::the_hall_is_hollow`
are what say so, and both refused the floor until it was bedded.

Still laid in pieces, because a box cannot curve and the pieces are what
let the lap bury the faces that would otherwise stop a walk dead.

**And the ball does not hold you up indoors.**

`stops_you` offers `patch_at` everywhere up here, which is right outside
and wrong in the hall: the ball crosses the boards, standing 0.45 over
them at the hall's middle and 0.43 under them at its gables, so held up by
it you walk over the floor in the middle of the room rather than on it,
and the furniture is a hand's breadth under your feet again. `under_a_roof`
asks the hall's own air, carried and bedded the way the hall is, and the
patch is left off inside it. The doorway is outside that air, so crossing
the threshold you keep the yard under you until the floor's edge is a step
you take.

It asks the placed box rather than flattening the body with `sets_down`,
which is the placing undone and carries its error: at the hall's own
height that is two and a half metres, and as a doorway it is a threshold
that moves.

**What stops you comes from the same arithmetic as what you see.**

`solid_anchored` carries the anchor beside each box and `solid_turned`
rides them through `rides_from`. Before this the boxes were carried one
way and the meshes another, which is a floor you fall through.

**The walk needed nothing.** `world::walked` takes its frame from the box
under your feet, which is Jake's own rule from 2026-11-29, so a leaning
box is a leaning walk without being told. Only the eye had to learn:
`Arcade::turned` asks `valhalla::up_at` first, which answers for a point
over this ball's own ground and within `HOLDS_UP_TO` of it, and `None`
everywhere else.

**The ground is the ball and not a slab on it.**

What you could stand on was `ground`, 33 metres by 46, cut into four metre
tiles so each could sit on the ball where it is. The ball is drawn whole,
so past the slab's edge there was ground to see and none to stand on: walk
west past the hall and you went off the planet. Jake, 2026-12-16: *i
walked past a building and fell off the planet.* The slab's west edge is
the hall's own west gable, so there was nothing to stand on past that
wall at all.

So the yard's ground is `patch_at`, which is the field's answer to the
same question: one piece of ball, tangent where you are, carried with you,
eight metres across. The error on a tangent patch is the distance from its
middle squared over twice the radius, which on a ball of eighty is a
centimetre and a half two metres out, where the step probe and the sweep
both read it. `you_cannot_walk_off_the_edge_of_the_world` walks sixty
metres out and asks to still be on the ball, and its control is the
distance, since a walk that stops short of the old edge never asks
anything. The tiles stay for the hall's floor, which is not the ground
and does have an edge.

The slab is still what `up_at` reads as a footprint, and `ground` still
lays out where the buildings go. What it no longer does is decide where
there is anything to stand on.

**And which way it is asked matters, not just how high.**

Height on its own claims the bridge. The ball curves away under the deck,
so a point sixty metres out along it is only twenty-two metres over the
ball and well inside `HOLDS_UP_TO`; taking this ball's up out there tipped
the player's head forty degrees while they stood on rigid stone, and the
climb saw it as a camera 0.85 over a deck it has to stay 0.9 above. The
bridge comes in from the east and is the one built thing up here that is
not on this ball, so the cut is the east edge of the slab `ground` lays,
which laps a metre under the landing: the hand-off falls where the lane
crosses the crown and the two ups agree.
`this_ball_holds_you_up_over_its_own_ground_and_not_out_over_the_bridge`
holds it with the height test as its own control.

**East is the whole of the question.** It was the whole slab at first, all
four edges, which was right while that slab was also the only ground. It
is not any more, and the other three edges were refusing a body standing
on this ball: `up_at` said no and the big world answered instead, which is
twenty-nine degrees of tilt and it leans a different way out of each edge.
They are not far out, either. The slab runs from the hall's own west gable
to seventeen metres east of its middle, and twenty-three either side, so
one step west past that wall was a step into the big world's up. Jake,
2026-12-16: *i still walk slightly tilted to the right or the left.*
Walk far enough round the back of the ball and the flat reading comes east
again, which this still refuses; that is two hundred and fifty metres of
empty ball away.
`the_eye_is_level_with_the_ground_under_your_feet` walks west out of the
yard and then north out of it and holds the eye within a fifth of a degree
of the ground under the feet, with the four-edged slab as its control.

**And the view is square to this ball, which down below it is not.**

`Arcade::rolling` is the up the camera holds, and spec 0047 left it at
the world's own `Y`: Jake was shown both readings down the village street
on 2026-11-30 and chose the lean, because what the curve is for is not
levelness. Down there it costs a degree or two.

Up here the same reading is twenty-six degrees, and it tips a different
way as you cross the yard, because this ball is eighty metres across
where that one is three thousand. Jake, 2026-12-16, having walked it:
*i'm mostly annoyed by the camera not being vertically perpendicular to
the globe as i walk around.* So `rolls_to` is this ball's own up where
`up_at` claims you and `Y` everywhere else, which leaves the village as
he chose it.

**It turns at a rate rather than easing**, per `ROLLS_AT`. The hand-off
at the crown is a step change of twenty degrees and wants watching rather
than cutting; everything else is the slow turn of walking, two degrees a
second, and an ease leaves the view permanently behind that while a rate
follows it exactly. `the_view_rolls_square_to_the_ball_you_walk_on` walks
east out of the yard and over the hand-off, holding the view within a
twentieth of a degree of square and the roll to a degree a frame. Its
control is the old reading, which is twenty-six degrees out.

**And the walk asks the same question the eye does**, per
`world::upright`. The walk probes for the floor along one direction and
throws away a box whose own up disagrees with that direction, and both
readings were the big world's. Ninety degrees round this ball the ground
underfoot therefore counted as a ceiling: Jake walked there in fifteen
seconds on 2026-12-16, *i think i fell off valhalla. started spinning and
it didn't make sense*, and his own run falls at ninety point one degrees.
He had not fallen off it. It had stopped being under him, and the fall
that followed was along the big world's down, which from the side of this
ball leads away from it rather than onto it.

So `standing_in` reads `upright`, which is this ball's up where `up_at`
claims a point and the world's everywhere else, and a body in the air up
here falls to the ball it is over. The ground was already the whole ball,
per `patch_at`, so with the frame right you walk round the side of it and
under it: `you_can_walk_round_the_side_of_this_ball` walks from the yard
to the bottom, a hundred and eighty degrees, held square and never
falling.

**The east cut is the crown's own hemisphere**, not the whole of the flat
reading. Round the back the flat x comes east again, which cost nothing
while the far side was unreachable and threw you off the bottom of the
ball once it was not. The bridge is over one hemisphere; the other cannot
hold it.

**And the eye asks what the feet are standing on**, which is the answer a
line on the map cannot give. The cut was every point east of the slab, and
that line runs clean across ball ground: walking home from the west face
Jake crossed it twenty-seven metres north of the bridge, standing on this
ball with nothing at all above him, and the view swung twenty-two degrees
at `ROLLS_AT`. *the camera did a rotation out of nowhere*, 2026-12-16.

Two things came of it, kept for two reasons. The cut is the deck's own
lane now, `LANDING_WIDE` across and reaching east as far as this ball
holds anything, since past that the lane only takes the ball's ground away
from a body walking under it. That is what `up_at` answers and what the
walk reads, which cannot ask the ground without asking itself. And
`rolls_to` asks the ground: anything within `ON_THE_BALL` of this ball's
own up is this ball's, the hall's floor included, and the deck is twenty
degrees off by the time the ball has curved away under it. The eye is
exact where the lane is only near enough, which matters directly under the
deck, where a body is inside the lane and still standing on the ball.

With nothing underfoot the eye falls back on the lane, so a jump in the
yard holds this ball's up and one on the deck holds the world's.
`walking_home_across_this_ball_turns_nothing` walks his line; its control
is the pair, which swings at the frame he saw it.

The steading's picture was blessed with this fault in it, eleven
centimetres outside the old cut, and it stands square now.

## Two frames, and the height told them apart, 2026-12-17

This place is carried rigidly from the bridge's top and the world is bent;
a flat offset read back through `world::flattened` is stretched by the
ratio of the two radii. At six hundred metres that is a factor of 1.19 and
a couple of metres, which is why it sat here unnoticed with a note saying
the error was small. At twenty-six hundred it is 1.82 and tens of metres,
and three things broke at once:

- `valhalla::up_at` asked the lane question of a flattened point, so a body
  standing in the yard read as standing under the bridge and the ball
  stopped holding it. Walking east out of the yard fell off it in a second.
- The air said you were out of doors inside the hall, because
  `valhalla::inside` was asked of a flattened eye.
- Two walk tests measured how far they had got with the same stretch in
  their arithmetic, and a third carried a pose captured off one of Jake's
  own runs, which is a point in open air a mile under the ball now that the
  ball has moved.

`valhalla::off_the_top` is the undoing of the rigid carry, which is what
all of those wanted. `sets_down` is that plus the footprint question and
stays test-only: the lane is asked of points out over the deck, which are
off the footprint by construction, so the gate would answer none of them.

**A pose captured off a recording cannot follow the thing it stood on.**
The west-face walk now derives its start from the ball: a hundred metres
west in the ball's own plan, which is the seventy-one degrees round where
his fall began.

 — `tests::walking_home_across_this_ball_turns_nothing`,
`tests::the_eye_is_level_with_the_ground_under_your_feet`,
`valhalla::tests::this_ball_holds_you_up_over_its_own_ground_and_not_out_over_the_bridge`

## Acceptance criteria

- A body walks round the side of this ball instead of falling off it, and
  stays upright all the way
  round. — `tests::you_can_walk_round_the_side_of_this_ball`
- Walking home across it turns nothing, where crossing the yard's east
  edge north of the bridge used to swing the view twenty-two
  degrees. — `tests::walking_home_across_this_ball_turns_nothing`
- The view rolls square to the ball you are standing
  on. — `tests::the_view_rolls_square_to_the_ball_you_walk_on`
- This ball holds you up over its own ground and lets the bridge's own
  lane
  alone. — `valhalla::tests::this_ball_holds_you_up_over_its_own_ground_and_not_out_over_the_bridge`
- You cannot walk off the edge of the
  world. — `valhalla::tests::you_cannot_walk_off_the_edge_of_the_world`
- The eye rides level across it, so walking the yard is not a rise and a
  fall. — `tests::the_eye_rides_level_across_the_steading`
- A walk in a frame is a walk in that frame and not along the world's
  own up. — `world::tests::a_walk_in_the_frame_is_not_a_walk_along_y`
- The sill runs under the doorway and lies flat there —
  `valhalla::tests::the_sill_runs_under_the_doorway_and_lies_flat_there`
- What holds you up in the hall is the hall's own boards and not the ball
  it stands
  on. — `valhalla::tests::the_halls_boards_are_what_holds_you_up`
- The way in is a step you can
  take. — `valhalla::tests::the_way_in_is_a_step_you_can_take`

## What it is not

The join at the landing is a seam. The bridge is carried rigidly and this
ball is not, so the landing's far edge stands proud of the ground beside
it by the ball's own drop over `bridge::LANDING_OUT`, which at eighty is
thirty centimetres. That is a step and it reads as a stone platform's
edge, so it stays until it does not.

The radius is eighty, which Jake picked on 2026-12-15 from four renders of
the view out from the landing. It is the smallest of the four and the one
that gives the most sky, because the camera stands on the ball looking a
little down and a tighter ball falls away under it sooner. The cost is on
the other side of `set_into`: a rigid building is bedded twice as deep as
it was at a hundred and sixty, which for the hall is forty-five
centimetres at its middle.

## 2026-12-27: something is happening with vertical motion

Jake, having strafed across the yard and done nothing else.

The eye lags the feet by design, so a stair is climbed by the body and
not by the view: spec 0054. What it lagged was a height, `self.eye`,
and the only thing the camera ever read was the difference between that
height and `at.dot(over)`.

On this ball that difference moves without anybody climbing anything.
`over` turns a degree and a half for every metre walked up here, and
`at` is twenty-six hundred metres from the world's origin, so the dot
carries most of that distance round with it: four metres of strafing
swung it 0.73 of a metre. The eye chased that and the view rose and
fell by most of a head's height, which from inside is the ground
breathing.

It is the same fault as the one `stand` found in the pose's fourth
number, where the same dot put the eye 417 metres under the floor. A
projection of an absolute position onto a rotating axis is not a
height, and three places had treated it as one.

So the lag is kept as the lag: `Arcade::eye_behind`, how far the eye is
below the feet, fed by the rise the body actually made that frame,
which is a difference between two places the body has been rather than
between two projections of where it is. The flat world is untouched,
since there `over` is `Y` and the two readings agree exactly.

Everything that set the eye to a height now sets the feet and lets the
camera sit `EYE` over them, which is one way of saying where somebody
is standing rather than two that have to agree. The pose's fourth
number is a readout and no longer a setting.

`the_eye_rides_level_across_the_steading` walks the yard the way he
did. The control is feeding the lag from the dot again, which stands
the camera 0.42 off the head where the fix holds it under 0.02. Every
other test over this eye drove `eased_eye` with a staircase, which is
the arithmetic and not the place, so none of them could have seen it.

