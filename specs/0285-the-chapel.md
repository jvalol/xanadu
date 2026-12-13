# 0285: the chapel

**Status:** implemented
**Date:** 2026-12-13

## Goal

Jake: *now furnish the chapel*.

There was no chapel. `village::built` made six cabins and the barn, and
that was the seven. So this builds one and then furnishes it.

## Where it stands

Set back off the north side at the east end, which Jake chose from three.

You come into the village from the east, so a chapel closing that end
would be at your back when you arrive and you would only find it by
turning round. Set back off the fronts' line it is passed on the way in
and stands in view down the street's whole length, and it leaves the
arrival view down the street open. Standing a little apart from the row
is also what a chapel does.

The other two were closing the east end, and the common where the fire
stands, which is open ground on purpose.

## A third kind of building

`Built::open_to_the_roof` was `render.is_none()`, and one building with no
render meant the barn. That held for exactly as long as the barn was the
only thing out here that was not a house.

A chapel is open to its own roof like the barn and limewashed like a
house, so the one flag could not say both. `village::Kind` is `Cabin`,
`Barn` or `Chapel` now; `render` goes back to being only what a building
is painted, and `barn::built` and `chapel::built` each find their own
rather than finding whatever has no render.

`village::tests::the_street_has_something_to_be_a_street_between` already
wanted this. It filtered the street's fronts by `render.is_some()` and
then asserted each was three storeys, which the chapel at one storey would
have failed. What it means is cabins.

## Its own openings

A chapel takes none of the village's windows. Square panes in bays with
shutters on them are what says house, and that is what the building is
trying not to be. `village::openings` asks `chapel::openings` first and
takes its answer whole.

`Hole::Lancet` is a third kind of hole for the same reason `Kind` is a
third kind of building. `village::casements` takes `Hole::Window`, so a
lancet is left to `chapel::glazing` by being its own kind rather than by a
filter somebody has to remember to write.

Four down each side wall, one over the altar, one over the door: eleven in
a building the other six would have given six.

**The door is in the middle of its gable.** A house's door takes a bay off
to one side, which is what a front with four windows and a door in it
looks like. A chapel has one door, one window over it and nothing else on
that wall, and off-centre the two read as a mistake. Caught from inside,
looking back at a door and a window standing apart.

## The roof is the room

The outside is a fifty-five degree pitch, low to its eaves and ten metres
to its ridge, which is what makes it a different shape from the street's
fronts rather than a smaller house. The first build then put a flat lid
across it at five metres and the inside was a hall with pews in it.

The chapel is the one building in here with no ceiling drawn. It keeps the
slab as a collider, since nothing can reach five metres and a hole in a
collider is a hole, and what it loses is the lid. The roof's own underside
is what you look up at, the gable ends already draw both faces per spec
0279, and four tie beams and a ridge piece say there is a frame holding it
up.

## The lane is the aisle

One aisle a metre and a half wide, seven rows of pews either side of it
running out to the walls, a chancel step across the end and the altar on
it with its cloth, its cross and two candles.

The pews stopped 0.45 short of each wall at first, which is a gap you can
see down and cannot walk down, and the skill this room was furnished by
names that as its own fault. A small chapel has one aisle.

**A pew is a frame and not a slab.** Each one was a seat, a back panel from
the seat to the top of it, and a standard at each end, and seven rows of
that down a nave is one surface the colour of a plank: each back closes off
the row behind it, so there is nothing to see past the first. What a bench
actually is, is boards with air between them. The seat stands forward to
leave a slot at the small of the back, one board sits above that, and the
top rail has daylight under it and oversails a little at each face so the
light catches its edge. What you see through now is the floor.

**And a pew end is shaped.** It was one board, square from the floor to
the top, which is a shape no bench has ever been. The real one is full
depth where the seat lands on it and the depth of the back above that, and
the sweep between the two is the piece you recognise it by. A foot under
it and a capping on its head keep the plank off the floor and off the air
at each end.

Four steps over sixteen centimetres was a staircase: the front edge has
thirty-two centimetres to travel, so each step jumped eight sideways for
four up and what the eye got was a flight of stairs with a seat on it.
Eight over thirty is about forty-five degrees, which is the angle the
sweep wants, and the easing is slow at both ends so the curve is tangent
to the upright where it leaves and where it arrives. The cost is a hundred
and sixty boxes a chapel, which the suite feels as about five seconds.

The cross aisle in front of the chancel is a metre and a half and was one.
A body stepping off the chancel beside the altar came straight into the
corner of the front pew and stood there shuffling: the wish presses it
into the box and the box presses it back out along the corner's diagonal.
Widening it did not fix that on its own, because steered at a door eight
metres off the body meets the pew almost square however much room it had
first. Given the mouth of the aisle to make for it walks round in one go,
which is what anybody playing does, so the test routes by waypoints the
way `cabin::tests` already learnt to against the table in spec 0282. The
wider cross aisle stays, at the cost of an eighth row, because a metre
between a step and a pew is a metre.

## The rail, and the floor it gave a reason to

The metre and a half between the front pew and the chancel step had
nothing in it. Bare floor that size is not a space, it is something
missing, and from the door it read as a room half furnished.

What belongs there is the altar rail. It is what divides the chancel from
the nave, it is what the step is a step up from, and it is somewhere to
kneel, so the floor in front of it is empty for a reason rather than by
omission. A top rail on turned balusters, a post either side of the gate
where the aisle runs through, and a kneeler along the nave side of it.

The balusters are `glass::baluster_mesh`, which the bridge's balustrade
already stands on. A vase over a foot, a long stem and a collar under the
rail is the same shape at either size, and a second profile saying the
same thing is a second thing to keep in step.

**The kneeler was a board floating off the floor.** Nothing held it up
and nothing was on it, which from a seat away is a plank somebody left
leaning. A kneeler is a pad on a board on brackets and all three have to
be there: the brackets because a thing with no legs reads as a mistake,
and the pad because the one place in this room a knee goes is the one
place that should not be sawn oak. The pad is set in from the board at
every edge so the board shows as a lip all round it, which is the
difference between upholstery and a second plank, and it is the village's
stone colour, which reads as a dusty red and is the only thing in here
that is neither brown nor limewash.

**Where it stands is decided by how wide a body is.** Nine tenths of a
metre, so wherever the rail goes there is a strip in front of it where a
body laps it and cannot turn. Put against the step, that strip is the
whole first half-metre of the chancel: walking the chancel's edge toward
the gate a body sticks on the rail, which the walk out found. A third of a
metre off the step the strip is the last ten centimetres before the edge,
which is a lip nobody walks along anyway. So the rail stands off the step,
and the third of a metre behind it is a lip and not a walkway.

**And the chancel had to grow.** It was two metres deep with an altar
eight tenths of that standing three quarters of a metre back, so once the
rail went in there were seven tenths between the altar's cloth and the
rail: a body could come through the gate and then not walk out of the slot
sideways. That is the same fault as a gap you can see down and cannot walk
down, one storey up in cost, and no amount of moving the rail fixes it.
Half a metre more chancel gives one metre twenty three in front of the
altar, and six tenths more building keeps the back pew's standing room
inside the door. The cross aisle keeps its metre and a third because the
pews went back with the step.

The walk tests are one route now, written once and taken in both
directions, because they are the same way: up the aisle, through the gate,
along in front of the rail, and up beside the altar. It turns where there
is room to turn rather than at the corner of the altar, which is what
anybody playing does.

## One lamp and not three

The lantern hangs over the nave. The altar's two candles were lamps as
well at first and the chancel came out a white blob with the walls washed
to white behind it: three point lights in a room six metres by eleven is
not a lit room. They are drawn and they glow, and the light in here is the
one lantern.

## The gate had no gate in it

The rail was built with a gap at the aisle and two posts either side of
it, and a gap between two posts is a gap. It has two leaves now, open.

**Closed is not an option.** The gate is the only way through the rail
and the aisle is the way to the altar, so whatever is drawn there has to
leave the way through.

**Folded flat along the rail** is where an open gate really sits, and it
was built that way first. From every seat in the house the rail is then
in front of it and you cannot see it at all, which is the fault being
fixed rather than a fix for it.

**Swung into the chancel** fits nowhere. A leaf is seven tenths of a
metre, the altar's cloth stands one metre twenty three off the rail, and
a body is nine tenths across: between the leaves' ends and the altar
there is no stretch of chancel wide enough to turn in.
`the_chapel_is_walked_from_its_door_to_the_altar` said so, before any
picture was taken, which is what it is for.

**So they open into the nave**, where there is the whole aisle. They take
four and a half centimetres off each side of a gap of one metre forty,
over a stretch of seven tenths, and the pews are another metre and a half
back.

A leaf is half the opening and is not written down as a number. A gate
fills its own opening, so it is measured off `aisle`. The hinge stile
buries its last centimetre in the rail, which is where a hinge stile
sits.

No new test. The two walks above are what holds this, and they are what
rejected the first two answers.

## Two things that were quietly wrong

**A colour times a scalar takes its alpha with it.** `VILLAGE_SURROUND *
0.52` is a darker surround and a half-transparent one, and the chancel's
step came out a sheet of glass laid over the pews. Everything shaded in
here multiplies the three and keeps the fourth.

**A lancet's middle was on the floor.** Written as a `place` whose `up`
ran from the sill's height down to the floor, it came out at the floor,
`Aabb` sorting the pair and `min` taking the lower. The cut is driven by
`low` and `high`, so the holes themselves were right and what was wrong
was anything that reads `middle`. Nothing did except
`village::tests::nobody_walks_out_through_a_window`, which found it.

## Tests

- `chapel::tests::the_chapel_is_walked_from_its_door_to_the_altar` and
  `chapel::tests::the_chapel_is_walked_back_out_of`, by the aisle and up the chancel
  step beside the altar. Controlled with the aisle narrowed to a tenth of
  a metre, which leaves the body in the nave both ways.
- `chapel::tests::nothing_in_the_chapel_stands_inside_its_door`.
  Controlled with the chancel run the length of the room, which puts the
  step in the doorway. Controlled first with an extra four rows of pews,
  which it passed, because the aisle runs to the door and no pew can ever
  be in it: that control proved the control.
- `chapel::tests::the_chapel_has_headroom`. Controlled with the tie beams
  dropped to 0.8.
- `chapel::tests::no_lancet_is_a_way_out_of_the_chapel`, which is
  arithmetic and not a walk: in here the pews stand between the middle of
  the nave and both side walls, so the village's own walk never reaches a
  side lancet and would pass whatever they were. Narrow or high and not
  both, which is the reading that test already took. Controlled with a
  lancet both widened past a body and dropped to the floor; widened alone
  or dropped alone it passes, which is the point.
- `chapel::tests::a_lancet_is_a_hole_and_not_a_panel`. Controlled with the
  surround back to the one box it was first drawn as.
- `chapel::tests::the_kneeler_is_held_up`, which wants more than one
  bracket under each pad reaching the floor. Controlled with the brackets
  shortened to a stub under the board, which leaves the pad on air.
  Controlled first by flattening them to nothing, which it passed, because
  a box of no height still has its bottom on the floor: the control has to
  move the bracket, not shrink it.
- `chapel::tests::the_rail_is_crossed_only_at_the_gate`, which drives a
  body at the rail at four places off the aisle and wants it stopped on
  the nave side: a rail with a way round it is a rail nobody has to use.
  Controlled with the rail dropped to thirty centimetres, under a stride,
  which the body walks straight over.
- `chapel::tests::a_pew_end_is_shaped_and_not_a_plank`, which samples down
  the end's own line at the knee and again above the shoulder. Controlled
  with the head run back out to the full depth of the pew, which leaves 86
  of 100 shut above the shoulder against the knee's 89.
- `chapel::tests::a_pew_back_is_boards_and_not_a_panel`, which samples a
  row across at the board's height and again at the gap above it and wants
  the second mostly open. Controlled with the back put back to the one
  panel it was first drawn as, which shuts the gap exactly as far as the
  board.
- `village::tests::nobody_walks_out_through_a_window` now takes every hole
  that is not a door, and skips one standing over a door: it drives a body
  at the hole's place on the plan and cannot tell a window it went out of
  from the doorway underneath it.
- `room::tests::no_room_lets_you_in_and_not_out` asks the village again.
  Its guard against lattices nobody can afford was three thousand square
  metres, and `village::around` takes in every building's footprint, so
  the chapel standing twenty metres north of the middle pushed the village
  past it and the village dropped out of that sweep in silence. The two
  grounds the guard exists to keep out are twenty five and thirty three
  thousand, so it is written against those now.
