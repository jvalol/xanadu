# 0296 Valhalla in the heavens

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake, over one evening and four asks: *valhalla could be so much higher in
elevation*, then *higher. it should be dramatically high, but accessible
without a long walk. on the bridge, give the user unnatural speed*, then
*it should read as being in the heavens*, then *i want valhalla to be
extremely high. this should be an accomplishment to even reach the bridge,
go higher. the bridge shouldn't be a chore, once you get to it and the
trail is complete it should feel like an accomplishment*, and last: *it
should be so high up it's among the stars*.

## Behavior

**Fifteen hundred metres.**

`bridge::RISE` is the one number. Valhalla rides on `bridge::top`, which
reads `high(1.0)`, so the hall, the steading, the landing, the watchman and
the gate all follow it. Twenty-six metres was six storeys of the hall and
read as a footbridge over a field. Fifteen hundred is above the cloud
decks, which hang at three hundred, five hundred and fifty and a thousand:
from the landing you look down on weather.

**The run stays at a hundred metres**, so all of it goes into the pitch.
(Struck by *It arcs*, below: the run is eleven hundred now, and the reach
this paragraph fits it inside was never a bound.)
Twenty-five degrees becomes eighty-eight. Eighteen metres of standing off
plus a hundred of run plus Valhalla's own thirty-two of depth is a hundred
and fifty of the field's hundred and sixty, and length is the one thing
there is none of.

A hundred and forty was tried first and rejected for the haze: the
rainbow's own bands washed out against it. Fifteen hundred goes straight
through the haze instead of fading into it, because the deck is nearly
vertical and the air you look along is the air right in front of you.

## The ride

At eighty-eight degrees there is nothing to walk. `bridge::ride` takes the
body while it is over the deck and puts it on `high` directly: push forward
and you go up the curve, push back and you come down it, stand still and
you stand still. Nothing on the deck is resolved against a collider at all,
so there is no riser to be stopped by, no step to be carried over and no
climb budget to be charged.

**Timed and not geared.** `bridge::RIDE_TAKES` is six seconds, foot to top.
The carry it replaces was a multiple of walking pace, which is a number
that means something different at every height: eight was two and a half
seconds at a hundred metres and would have been forty at this one. Seconds
read the same whatever `RISE` does next. `bridge::ride_pace` divides
`deck_long` by it, and `deck_long` is walked off `high` in pieces because a
raised cosine's arc length has no closed form worth writing.

**Along the surface and not along the run.** At the middle a metre of run
is twenty-seven of rise, so a pace spent on the run would throw you into
orbit there and crawl at both ends.

**And down as well as up**, which spec 0117's carry would not do. It
carried you one way on the argument that coming down you have gravity and a
view. Gravity down fifteen hundred metres of rainbow is four minutes of
holding nothing, which is the chore Jake asked not to have.

**It hands you over at both ends rather than holding you at them.** A clamp
at the foot keeps you on a bridge you are walking away from; a clamp at the
top stands you on the last tread with the landing one step west and no way
to take it. What takes you at the foot is the ground and at the top the
landing, which is only there once the deck is whole: a cut end still
clamps, so nobody is handed out over the air at a thousand metres.

**And it has you from the foot, not from 0.4 up.** `on_the_deck` asked for
a fixed height off the ground, back when you walked onto the deck. At this
pitch the ground 0.4 up is a wall and a body that had to reach it before
being carried stood at the foot for ever: ten seconds of holding W went
nowhere. It asks instead whether you are between the two ends of the tread
you are standing on, with a step of slack either side, which is the same
question said in the terms the thing is actually built in.

## What the height broke

Each of these was a passing test before the height moved and a failing one
after, and every one of them was telling the truth.

**The deck is no longer walkable, and three criteria said it had to be.**
That it left the ground at an angle you could walk at, that no tread rose
more than `walk::STEP`, and a control saying a coarser tread would not.
All three are struck. What replaces them is the ride.

**The treads are 0.5 and reach down to their own near end.** They were
0.12, then 0.045, then worked out from the pitch, each time to keep a riser
small enough to step over. Nothing steps over them now. What they still
have to be is a body, and a box a third of a metre deep under a riser of
thirteen left thirteen metres of air under every tread: a ladder of
shelves, which the ground query fell straight through.

**The landing's colliders ride from the top, like its drawing.** The deck
is laid on the ground box by box, each tread leaning with the ground under
it. The landing is one flat plate carried rigidly from `bridge::top`, which
is how it is drawn and how Valhalla is carried. Laid box by box instead,
its west end goes where the sphere's own stretch puts it: that stretch is
the radius plus your height over the radius, eight parts in a thousand at
twenty-six metres and half as much again at fifteen hundred. The landing's
colliders came out three metres west of the landing, with the first of them
standing across Valhalla's doorway and nothing drawn there at all.

**And a pose up there is carried, not placed**, for the same reason, which
is `valhalla::carries_pose`. `--go valhalla-hall` arrived twenty-two metres
west of the hall, in the air. The same fault at twenty-six metres had put
the camera on the hall's roof, which spec 0177 found and fixed by placing;
placing is the half-right answer and this is the other half.

**The bank's rim is written in turns of its own length.** The bank runs
from the foot to where the deck clears your head, which was nineteen metres
and is now five. Its four waves were picked in metres for the long one, so
the slowest of them no longer fitted inside the bank and its edge became the
one big lobe the waves exist to prevent.

**Two float tolerances were measuring arithmetic.** A tenth of a millimetre
between what you see and what you stand on, and the same between two treads
on the sphere. Both are f32 metres: at six hundred the float's own step is
already a tenth of the first bound, and at the top of the bridge a position
stands 4700 from the world's middle, where it is six ten-thousandths. Both
scale with the numbers now.

**The sign on the roof is read from the foot of the bridge.** Spec 0293
sized it against an eye at the landing, a hundred and thirty eight metres
off. The landing looks eighty-five degrees down at a roof it sees in plan,
where the sign covers three hundredths of a degree. From the foot it covers
eleven, and the foot is what looks at the building from outside now.

## What was tried and taken out again

**Telling the walk what gradient counts as ground.** `walk::RAMPS` is 0.6,
written for this building's stairs, and the deck at a hundred metres was
1.83: read through `RAMPS`, the deck a stride ahead of your feet stopped
being ground and you walked into it. The first fix threaded the gradient
through `walk::rides`, `walk::climbed`, `walk::walk`, `walk::walk_turned`
and `world::walked`, and forty call sites learned to say `walk::RAMPS`.

The ride then made all of it moot, because nothing on the deck is resolved
against a collider. Every caller was passing the one constant, so the
parameter was a constant with forty places to write it down, and it is out.
The lesson is the shape of the fix rather than the fix: the deck's problem
was never the walk's allowance, it was that the deck is not a thing you
walk.

**Substepping the frame.** With the carry at eight, the body outran the
collider resolution and came out through the deck at 0.69 of the way along.
Cutting the frame into tenths of a metre fixed it. The ride resolves against
nothing, so there is nothing left to outrun.

## It arcs, 2026-12-15

Jake, from the foot with a picture: *i like the heaven colors at the top, but
now the bridge is sloped very steep, it should arc like a rainbow bridge not a
wall to climb*. He picked six hundred up and eleven hundred across off four
side views.

**The shape is the ratio and nothing else.** `high` is a raised cosine,
steepest in the middle at `RISE * PI / (2 * RUN * LEVELS_AT)`, so an arc wants
the run at about twice the rise. Fifteen hundred over a hundred put that middle
at eighty-eight degrees, which is the wall. Six hundred over eleven hundred
puts it at 44.9, which is one in one, and both ends still ease flat.

**Which spends nine hundred metres of height on the shape**, because the two
cannot both be had. From the landing you still look down on the three cloud
decks, which hang at three hundred, five hundred and fifty and a thousand.

### The field's reach was never the bound it was written as

The run, the standing-off and Valhalla's own depth were fitted inside a hundred
and sixty metres, and that sum is written into `bridge::RUN`'s own note, into
`valhalla::DEEP`'s, and into one test in each. It stopped being true when the
world became a ball. `field::GROUND_REACH` is the patch of collider you stand
on and it follows you, per `field::ground`; what is drawn out there is the ball
itself. Each test asked only that a thing was within a hundred and sixty metres
of the gate, so neither survives a longer run and neither has anything left to
ask. Both are struck, the bridge's about staying inside the ground it stands on
and Valhalla's about staying inside the field.

### The fire's kerb was a tie and not a margin

`valhalla::FIRE_KERB` was written against `walk::rides`, across a body's
radius, which is 0.37, and five centimetres. That comes to 0.42, which is
`walk::STEP` to the digit, and `walk::STEP` is the other gate: `over_a_step`
lifts a body onto anything up to it, whole, in one frame. So the kerb cleared
one gate by five centimetres and tied the other, and a tie is settled by the
last digit of whatever carried the box onto the round world. Read in the body's
own frame, the trench stood 0.42000 over the floor with the bridge fifteen
hundred up and stopped you; at six hundred the same trench stood 0.41988 and
you walked the length of the fire through the flames, which is Jake's fault of
2026-11-11 come back. The test passed either way, because its own assert named
`rides` alone.

It is `walk::STEP` and five centimetres now, and the test asks about both gates
by a centimetre each.

### And the fire stands on the floor rather than in it

The trench's rim was flush with the boards, so from down the hall what you saw
was flames on a dark plane with nothing under them. Jake, 2026-12-16: *bring
the fire place or pit, whatever you call it, up so the middle isn't just on the
ground.* `HEARTH_COURSES` is four courses stepping in as they rise, which is
the arced container he asked about cut as steps; he picked it off four
renderings, against the hearth as it was, a plain plinth and a two course
version.

**Only the lowest course can be what keeps you off the fire.** It stands
`FIRE_KERB`, and everything over it is out of reach because of that rather
than on its own account. Narrow was tried first, on the idea that a ledge too
shallow to stand on refuses by itself: at 0.30 high and 0.22 out a body walked
up it and clean over the fire, and at 0.22 high it stood on the masonry and
stayed. A course under the gate is a step however little of it there is to
stand on.

So the kerb above is no longer the barrier and does not have to be one.
`FIRE_RIM` is 0.25, the height a rim round a fire looks like, where `FIRE_KERB`
is the height walking refuses. The test that held this asked about `FIRE_KERB`
by name; it asks about the lowest course now, whatever that is made of, and it
walks at the hearth from the floor rather than from the rim's own foot, which
stopped being the same place the moment there were courses under it.

**Nothing about the carry was wrong**, which is where this was looked for
first. Every collider near the fire is identical, to float precision, between a
rise that passes and one that fails.

### A landmark is read through one map

`landmark::posed` says which: carried for Valhalla's, laid for every other, per
*And a pose up there is carried* above. The line was written out in three
places and missing from a fourth, so flying straight up inside the hall flew
out through its roof and the test blamed the roof. That test also asked its
question along `Vec3::Y`, which is the world's up and not yours anywhere but
the arcade: eleven hundred metres west the two are seventeen degrees apart, so
a ray up leaves the hall through a wall and a flight up is a flight sideways.
It asks along `world::up_at` now, measures against the radius rather than
against `y`, and reads a turned box with `ray_turned` rather than through its
bounds.

### The verge stopped covering the deck's edge, 2026-12-15

`bridge::KERB_SKIRT` was `DEEP * 1.2`, a fifth over the deck's own thickness,
and its note said a fifth clears every pitch the climb has. The arc made that
false. The deck's cross-section stands square to its slope, so a slab `DEEP`
along its normal is `DEEP / cos` thick straight down, and 44.9 degrees wants
1.41 of `DEEP` before the clearance starts. Measured at the crown of the arc:
the deck fell 0.494 and the skirt reached 0.420, so seven centimetres of the
deck's side face stood in the open under each bar, from about 190 metres along
to about 830. That face is read at nought and one across the rainbow, which is
the strip of pure red one side and pure violet the other that Jake found in
November and this spec's rails were skirted to cover.

**The test went green over it for a fortnight because it had the same number
upside down.** `the_kerb_is_a_solid_bar_and_not_a_shell` put the deck's
underside at `DEEP / sec` where it is `DEEP * sec`, so what it asked for shrank
as the deck got steeper, which is the wrong way round and is slacker than the
truth at every pitch but level. It measures the swept bar itself now, vertex by
vertex, rather than a formula against a formula.

`bridge::kerb_skirt` is a function of where along the run it is standing, so
the bar hangs by whatever the deck is thick where it stands: 0.42 at both flat
ends, which is exactly what the constant was, and 0.56 at the crown. The two
cannot come apart again, which is the point of saying it once.

### The rail runs out where the drop does, 2026-12-15

Jake, standing beside the first few metres of it: *the ramps leading to the
rainbow don't quite land yet [...] the rainbow seems to compete for space
with them, and they make it hard to get on the bridge.*

**The last of those is the measurable one and it was true.** `walk::STEP`
is 0.42, the height this body steps over, and `bridge::KERB_UP` stood a
flat 0.52 over the deck from end to end. The arc leaves the ground so
gently that the deck is two centimetres up at a metre along and a quarter
of a metre at twelve, so the first stretch of the bridge was a road at your
feet behind a wall ten centimetres taller than you can climb. Measured on
the colliders: nought metres of the road could be stepped onto from the
grass. The only way on was the open end.

So `bridge::kerb_up` is a function of how far the deck has left the ground,
all of it by three metres of drop, which on this arc is forty-three metres
along. A rail is for a drop, and at the foot there is no drop. Sixteen
metres of road can be stepped onto now, and the ramps end by thinning into
the field rather than by stopping.

**It ran out to nothing until 2026-12-19.** Jake, standing a hundred and
forty-five metres up the deck and looking back down it: *the rails still
seem to end, the bridge goes on. if the bridge continues, why aren't there
rails guiding it to the end?* A rail is for a fall and it is also the line
of the road, and the second of those does not stop where the first does.
The taper is measured from nothing to three metres of drop rather than
from one metre to three, so the rail is as high as the deck has earned
at every point and there is no stretch of standing road with no line to
it.

**A floor under it was the first answer and it was wrong**, the same
evening. `KERB_LEAST` held the rail at 0.35 wherever there was no fall,
which is a rail standing on ground you cannot tell from the field: the
deck is flush with the grass for its first twenty to thirty metres at
every stage, the turf draws over the road there, and what came out was
two stone lines lying on a lawn, chopped into pieces by the turf. Jake,
from the field: *they should just melt into the ground like the bridge,
not cut off randomly and start again.* So the floor is gone and the
taper runs to nothing, which it reaches exactly where the deck does.

The two faults this has had are opposite and the fix is neither end of
the dial. A rail that stops at a metre of drop leaves standing road
unlined; a rail that never stops leaves lawn lined. Tied to the deck's
own height above the ground, the rail is there wherever the road is and
gone wherever the road is.

One function, because the drawn bar, the collider that stops you and the
test all read the height of the rail where they are standing, and written
out at any one of them the other two would be edging a different bridge.

### And the rail is drawn where it stands, 2026-12-15, undone 2026-12-19

The run-out above left the first twenty-five metres with a rail of no
height, and a rail of no height is still three swept faces and an end cap.
What it drew there was two flat pale ribbons lying along the deck's edges
and running out past the deck's own end into the field: in plan, a pair of
tines either side of a rainbow that stopped short of them. That is the
other half of *the ramps leading to the rainbow don't quite land yet* and
it was the visible half.

Drawn with the kerb mesh switched off, the same frame reads as a rainbow
coming out of a bed of gravel, which is what the gravel has been there to
say since spec 0117. So `bridge::kerb_starts` was where `kerb_up` first
lifts, the sweep began there and the near end cap stood there, and the
boxes skipped the pieces below it, a box of the rail's zero height being
the deck's own surface said twice.

**And the premise was wrong.** A bar of no height is three faces and an
end cap, and all of them are under the deck: the bar hangs from
`kerb_skirt` below the road to `kerb_up` above it, so where the top is
nothing the whole thing is below the surface and there is nothing lying
on the road to see. What `kerb_starts` actually did was stop the rail a
metre of drop early, which is the fault above. It is gone rather than
kept as a function that answers the foot, and the sweep and the boxes
both run the deck.

**The gravel was not the fault.** `BANK_AHEAD` was taken from three metres
to nine on the way to this, on the theory that the apron stopped too soon;
the same plan view at three and at nine is the same picture to within a
few pixels, so it went back to three. Written down because the next person
to look at this landing will have the same idea.

### The roofs were hung twenty degrees off their own walls, 2026-12-15

Jake, from a clip taken over the stores: *these roofs all look broken.*
They were, and not for the reason the courses were fixed for an hour
earlier. The pitches themselves were in the wrong place.

`Transform::with_rotation` sets a rotation rather than turning what is
already there, and `bridge::rides_on_top` returns a transform with the
steading's own turn in it. The roof pitches called the lean on the answer
instead of on the argument, so the turn was thrown away and every pitch
sat at a carried position wearing a flat frame's bearing. This place rides
a fifth of a radian round the ball from where its coordinates are written,
measured at 20.46 degrees, so the pitches hung that far off their own
walls: crossed over the ridge like flung planks, with the sky through the
gaps where a slope had swung clear of its gable.

They were the only thing in the building doing it, and the turf laid on
them has always had its lean in the right place, which is why the courses
looked wrong and the planks looked wronger.

### And the people were standing where the walls were not, 2026-12-15

Same clip, same family, written up in full in spec 0136. `stand` worked
out its own frame from the ground under the figure's own feet, which is
what everybody in the field and the village is doing and is right for
them. This place is carried from the bridge's top instead, and placing an
arc six hundred metres up stretches it by a fifth: a figure written
seventeen metres from the anchor was drawn 3.2 metres further out than the
wall beside it, and the one at the far store 6.4. A body is 0.9 across, so
every one of them was reliably inside something.

The hall's doorway, found the day before and still open, is a different
thing: that is a tie beam written across the opening, not a frame.

### What it costs

`bridge::TREAD` is half a metre, so the deck is 2200 collider boxes over the
run where it was 200 over the old one, and 2200 of the 7711 a body at the foot
is walked against. Nothing walks on them. Coarsening them is the obvious saving
and it is not free, because `bridge::on_the_deck` reads `TREAD` as well, as how
far over the deck the ride still catches you, and those two are the same number
only by accident. Not done here.

## Above the air, 2026-12-17

Jake, from orbit, with a screenshot of the planet and a gold smear lying on
its limb: *i think valhalla could be well outside the main planet's
atmosphere so it feels more literally among the stars.* Which is this
spec's own last ask finished rather than a new one: six hundred metres is
inside the troposphere, whose top is seven hundred, and the air as a whole
goes to sixteen hundred and eighty.

**Twenty-six hundred metres up and twelve hundred across.** That is nine
hundred metres of clear space over the air, and from a ring at
`moon::ORBIT` the place stands off the glow rather than in it.

**The run came down rather than up, which is the whole of what was learned
here.** The first build of this took the run out to thirty-two hundred, on
the old rule that the run wants about twice the rise for the arc to read as
an arc. This world is twenty thousand metres round, so thirty-two hundred
metres out is fifty-eight degrees of it: the curve drops the far end
fourteen hundred and seventy metres, Valhalla reads one degree *below* the
horizon from the foot of its own bridge, and the render is a thread going
up into cloud with nothing on the end of it. At twelve hundred the same
height reads forty-four degrees up, which is three times what it read at
six hundred.

The air's top is a share of the world's radius, `scaled(168)`, so above the
air always means above half a radius; an arc of the old shape to there is a
run of about a whole radius, which is sixty degrees round any world at any
size. Nothing is bought by a bigger globe. The other way out, thinning the
air so that six hundred metres clears it, was built and looked at: the
planet goes white and banded from orbit with no blue limb, which is worse
than the thing being fixed.

**What it costs, and Jake chose it with the two pictures side by side.**
From the field the gold heaven goes from filling a third of the sky to a
ball high overhead with a coloured thread under it. The slant from the foot
to the place is twenty-nine hundred metres against twelve hundred and
fifty, so everything up there reads less than half the size it did.

**The climb is held back into the second half of the run**, which is
`bridge::CLIMBS`, because an arc arches over what it arrives at and at four
times the height the arch opened from ten degrees to nineteen. See the
constant for the arithmetic and spec 0297 for what the gold has to do about
it.

**And the ride sets you down on the top.** A frame of the carry is
`ride_pace` over a sixtieth, which is nine metres of deck up here, and the
handover happened on the frame that would have passed the top: you were put
off up to nine metres short and walked the rest at four and a bit, which is
a second and a half on a six second ride. The carry now puts you on the top
itself and hands over from there.
 — `tests::the_bridge_is_climbed_at_the_pace_it_was_given`

## What the tests hold

- `bridge::tests::the_deck_carries_you_along_and_nothing_else_does` holds
  both directions and the four places that are not the deck.
- `bridge::tests::the_ride_takes_the_time_it_says` holds the six seconds
  against `RIDE_TAKES`, which is the whole of what the height cost.
- `bridge::tests::you_can_step_onto_the_road_at_the_foot` holds ten metres
  of road whose kerb a walk can step over, asked of the colliders rather
  than of `kerb_up`, since what stops you is the box and not the formula.
  It is what keeps the rail's taper under `walk::STEP` at the foot.
- `bridge::tests::a_rail_stands_wherever_the_deck_is_up` is the other end
  of the same taper: a run-out with nothing holding it could take the rail
  off the whole climb.
- `tests::no_draw_turns_itself_after_the_ground_has_turned_it` reads the
  source for the pattern, there being no other seam: a draw call is a push
  into a scene and a scene is not a thing a test can ask questions of.
- `bridge::tests::the_rail_runs_the_whole_deck` holds both ends of the
- And it melts into the ground where the deck does, never falling
  and never jumping, so it cannot cut off and start again. —
  `bridge::tests::the_rail_melts_into_the_ground`
  sweep: bar from the foot, and more than an end cap's worth of it in the
  last tenth of the climb, since a filter that ate the whole rail would
  pass the first half of it.
- `tests::the_bridge_is_climbed_at_the_pace_it_was_given` holds the same
  through the game's own loop at four refresh rates, which is the ride
  reached through the frame, the flattening and the placing. The frame
  work is what was wrong.
- `bridge::tests::nothing_rides_you_past_the_end` and
  `tests::you_cannot_walk_onto_a_span_that_is_still_coming` hold the cut
  end, the second of them against the field the arcade hands the ride.
- `valhalla::tests::the_hall_is_a_way_in_and_a_way_out` is what found the
  landing's colliders, and it walks with the hall's own carrying walk.
- `bridge::tests::the_treads_lie_under_the_drawn_deck` asks that a tread's
  top is the deck's height somewhere inside the tread's own span, which is
  true at any pitch.
- `bridge::tests::there_is_no_lane_under_the_bank` asks only where the bank
  stands taller than a step, which is where being stopped by it can happen
  to you.
- `beacon::tests::it_is_the_taller_half_of_what_the_bridge_sees` moved its
  eye to the foot.
- `valhalla::tests::you_cannot_walk_up_onto_the_fire` holds the lowest course
  of the hearth against both gates, by a centimetre each, as well as walking
  at it from the floor.
- `tests::flying_up_to_a_ceiling_leaves_your_eye_under_it` reads every
  landmark through `landmark::posed` and asks its question along the up where
  it stands, which is what the hall needed.

## Hand verified

`scratchpad/rise-26.png`, `rise-45.png`, `rise-60.png`, `rise-100.png`,
`rise-140.png` and `rise-250.png`, from the foot, which is the series that
chose the height. `stars-top.png` and `rode-up.png`, the second of them
replayed through the game's own loop from a log, which is how the ride was
checked before the test build would run.

## Not in this

**The named shot of the bridge.** `rooms::shots` aims it part way up the
deck, so at this height it frames cloud and a thread of rainbow. Reframing
it is a change to `media/rooms/bridge.png`, which is Jake's picture.

**What Valhalla stands in.** Spec 0297.
