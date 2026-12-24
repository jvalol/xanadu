# 0133 Elysium

**Status:** implemented
**Date:** 2026-11-23

## Goal

A second paradise, reached by walking into the glass sphere of spec 0064,
which turns the room about so its own stair now goes down to a shore, across
water, into a garden in daylight with nobody in it. Walking back up the stair
and into the sphere puts you back. Nothing in the building says it is there.

## Why a second one at all

Jake, on the day the arcade took the name xanadu: valhalla is something to be
reached, and we could add an elysium. i could see the mirror ball room being
the gateway after some other kind of journey or whatever is suitable for that
legendary place.

The name settled the shape of it. Xanadu is a pleasure palace on earth and
not an afterlife, so it sits beside the places it contains rather than
competing with them: you wander the pleasure dome, and the heavens are
through their own doors. Valhalla is one. This is the other, and the two have
to differ in more than their furniture or the building has said the same
thing twice.

**They differ in what they are for.** Valhalla is earned. Five deeds, a
bridge visible from the first minute, a watchman at the top who opens it. It
is the public prize and the building announces it. This one is not announced
and not earned, and spec 0036's rule is the whole reason: somebody who never
finds the trail should not be able to tell it is there. That rule was traded
away once, for the site, on 2026-11-07. Nothing here trades it again.

## Where it is, which is nowhere

**Through the sphere, and not across the field.** Spec 0064's room stands
a storey over the nook, 3.5 metres by `glass::UP`, with one object in it: a glass sphere traced
against the building's own geometry. You already see the whole building
through it, bent. Going in is the one threshold this building has that needs
no door, no key and no sign.

**And this is what makes the rest of it possible.** The building has one sky,
and that is deliberate: spec 0055, "There were two, the garden's and the
field's, each plainly visible from under the other, and they were made one
deliberately." Spec 0056 parked Valhalla's aurora on those grounds and spec
0060 repeats them. Valhalla has to share the sky because you can stand in the
field and see both.

Reached through the sphere, this place is nowhere you can see the building
from, and nowhere the building can see. The rule protects against two skies
in one view, and there is no view that holds both. So it may have its own.

**And its own is cheaper than this spec first assumed.** The sky is not a
dome standing in the world. `Scene::backdrop` hangs it off the eye, gated by
`sees_outdoors`, so a second sky is the backdrop drawn with other colours
while you are here rather than a second piece of geometry at a safe distance.
Distance is still wanted, so that nothing of one place is in frame with the
other, but it is not what makes the sky possible.

**That is a decision and not a detail.** Spec 0055 asks that whoever builds a
second sky do it on purpose. This is that, taken on the one ground that makes
it safe, and it is the first thing to re-examine if this place ever becomes
visible from anywhere.

## What is in it

**Water to cross, and the crossing is the journey.** The Greek way in is over
water, which is also the way this one avoids being the Norse one again: a
bridge is Valhalla's. The building's water today is the baths' pool and the
garden's pond, both small, so an expanse is new geometry.

**A garden with nobody in it.** Spec 0033 draws people and spec 0038 is a
room whose whole point is other people using it. Valhalla has figures in it,
none of them fighting. This has none at all, and the emptiness is the thing
it is saying.

**In daylight.** The building runs a day in `sky::DAY`, twenty seconds,
and whatever hour you arrive at is whatever hour it is. Here it is morning
and stays morning.

**It is not the zen garden again.** The building already has a garden off the
hall with a pond in it. Three things have to be different in the first frame
or this is that room with the figures taken out: it is in daylight when the
building may be at night, there is nobody in it, and you crossed water to
reach it. If a first build does not read as somewhere else within a second of
arriving, the answer is not more planting.

## What guards it

**Nothing.** Spec 0063 took the watchman's riddle away because the bridge
only rises once every station is given, and a riddle on top of that was a
second lock on a door that was locked. The same reasoning holds here: if the
way in is a sphere nobody has been told about, a test at the threshold is a
second lock. Finding it is the whole of it.

**And nothing counts at you.** No panel, no "3 of 8 found", per spec 0036.

## How you get in

Jake: walking up and into the sphere turns the room around with some kind of
wormhole or blackhole effect, so you walk into the same room but now the
stairs are in front of you. and then down them is elysium.

**The threshold and the journey are the same act.** Three ways in were put up
before this and all three were a lock by another name: only after Valhalla,
which makes it earned by the trail; on entering water elsewhere, which is a
key; on time spent, which needs a counter spec 0036 forbids pointing at you.
This is none of them. You walk at the glass, and the way back out of the room
is the way on.

**What it rewards is going back down.** Spec 0064's stair climbs a storey
from the nook's far wall to this room, fourteen risers and 3.5 metres, and the one thing nobody does
in a building is walk back down a stair they have just come up to see whether
it still goes where it went. Here it does not.

**The room is the same room to walk through, and two rooms to build.** The
glass room stands over the nook and its stair comes down into the nook, so
one piece of world cannot give that stair two bottoms. What is built is a
second copy of the room, elsewhere, whose stair goes down to the shore, and
the sphere moves you between them while the effect is covering the screen.
Valhalla is the precedent: a whole place built somewhere else and walked to.

Said plainly because the first draft of this spec claimed nothing was built
for the other state, which was a claim about what you experience written as
though it were a claim about the geometry. You experience one room turned
about. What exists is two.

**The effect is the sphere's own index.** `Scene::lens` takes one, which is
how spec 0064 makes glass and how spec 0122 reads `glass::MIRROR`. Driving it
is the room folding into the glass and back out, and it costs no new pass,
no second render target and no full-screen shader. This is a proposal rather
than Jake's: he asked for a wormhole or a black hole, and this is the
cheapest thing in the engine that looks like one.

**And it is the same walk back.** Jake: and walking back up the stairs and
into the sphere puts you back. So the route out of Elysium is the route in,
read backwards: up the stair, into the glass, and the room turns again with
the nook at the bottom of it. One door, used twice, and the building is never
further away than the way you came.

That is also what keeps it from being a trap. There is no second mechanism to
find, nothing to work out, and nothing that can be missed: whoever got in
already knows the way out, because it is the way they got in.

**Arriving does not take your hands off the keys.** The crossing let go of
everything held, which is what `focus_changed` does and is right there: a key
down when the window goes away is down for ever. Nothing goes away here, so
what it did was stop you still in the room you had just reached, with the key
down and nothing to do but lift it and press it again. Jake: after moving
through the sphere the first time if i'm still holding forward my motion
stops.

**One sphere each, and only yours takes you.** There are two of them: spec
0064's and the copy of it here, standing 4.2 apart inside one room. Reading
both made the walk above impossible. Arriving leaves you facing the sphere
you came from with that room's stair beyond it, so walking to the stair
walked you back into it, and holding forward for twenty seconds crossed
thirteen times without reaching anything. Which sphere is yours is the layer,
which is the one thing that already knows. Only yours is drawn as well, so
the other was a door standing at a piece of empty air.

**The way out has only the dark.** The arc runs nought to two so the second
half is the first read backwards, and that was meant to be the room arriving:
the copy's own ball at full size shrinking back onto its plinth. It is not,
because arriving leaves you facing the stair and the ball you came out of is
behind you, at -0.997 of your look and nine tenths of a metre back. The whole
unwind of the swell and the bend is drawn where you cannot see it.

So the only thing the way out has is the frame uncovering, and read backwards
off the way in it was a sixth power, which is a curve that has already
finished: two tenths of a second of lift and half a second of a room standing
still. Jake: it does still feel a bit binary, like there's a warping effect
but i land in the same room before it snaps to the next one.

Straight on the way out, then, and the sixth power only on the way in, where
the hole is in front of you and has to stay out of the way until the end.
Turning the sphere behind you into something worth seeing is the other way
and is a bigger piece of work: it wants the arrival to face something other
than the stair, which is the one thing about this crossing Jake asked for by
name.

## The three that were open, and how they settled

**What counts as walking into it is settled.** You cannot literally enter.
The plinth is 0.9 across and a body is 0.45, so you stop 0.90 out from the
sphere's axis; at an eye height of 1.55 against a centre at 1.62 the glass is
0.616 out, which holds you 28 centimetres short. `ball()`'s own note that
"walking at it is walking into it" is about it filling your view, not about
entry.

So the trigger is that you are *still walking* into it: your wish is forward,
the plinth is not letting you go anywhere, and the ball is what you are
looking at. Leaning your forehead on the glass and pushing.

**It cannot fire while you stand and look**, which is the whole reason it is
this and not proximity. Spec 0064's room exists to show refraction and
anybody who walks up to see it would trip a proximity trigger every time.
Standing is not walking, so the exhibit is untouched and no geometry moves.

Narrowing the plinth to about 0.2 was the other answer and would have put
your eye 7 centimetres inside the glass, which is truer to the image. It was
turned down for what it costs: spec 0064 argues at length about where the
plinth stands and never about how wide it is, so the number is free, but the
room has a reference picture of the ball on its plinth from 2026-11-12 and
this is a draft. Jake's call, 2026-11-23.

**Where the water is is settled.** The stair lands on the near shore and the
garden is across the water. Jake's call, 2026-11-23.

**Because the phrase only reads if the water is between you and it.** A
garden in daylight across water, seen from the head of a stair a storey up,
is a thing you walk down towards. Landing on the far side spends the
water as scenery you have already passed, and the descent then descends
towards nothing in particular.

**Crossing is wading, and the baths already have it.** `spa::pace` takes you
to `spa::WADE`, 0.42 of walking, while your feet are under the surface. Shin
deep and bright, slowed to less than half, for as long as it takes. Nothing
new is needed and nothing is being asked of you: it is not a puzzle, it is a
distance.

**It is not the pool and it is not the pond.** Those are the two pieces of
water this building has and both are things you look into. This is the first
one that is a distance rather than an object, which is also the first
difference that will be visible in the opening frame.

**How far it is across is settled.** About thirty-five metres, which at
`spa::WADE` is a touch over twenty seconds at a walk. Jake's call,
2026-11-23.

**Measured in time rather than in metres**, because the number that matters
is how long you are in the water. `SPEED` is 4.2 and `spa::WADE` is 0.42 of
it, so wading is 1.76 a second: thirty-five metres is twenty seconds across,
or ten at a run if running works in water, which nobody has checked.

**Twice the hall and a third of the bridge.** The hall is 19 along, the
garden 16, and the bridge to Valhalla 100. Rivalling the bridge would be
competing with the one long walk this building already has, and the two are
meant to feel unlike each other: one is a climb you labour up, the other is
a slow walk across a flat bright thing.

**And it is a round trip.** You cross it again every time you leave, which is
the argument against anything longer. Sixty metres is a better first arrival
and a toll on every departure after it.

**This is not the field's problem.** Spec 0040 made a field with no far side,
generated as you walk into it and thinned past `GROUND_REACH` at 160. This
has a far side and you can see it from the top of the stair, so none of that
machinery is wanted: it is a measured crossing, not an horizon.

## It was dark, and none of it was the planting

**Jake, 2026-11-27, standing on the near shore:** *elysium looks really
bare.* Three faults, all the same shape, and all three were making it dark.
The place has been built since 23 November and this is the first time
anybody stood on that shore and looked.

**The sky was not drawn at all where he was standing.** `sees_outdoors` is
`Room::can_see_outdoors`, which is the building's room asked about the
building, and this place stands on the arcade's own x and z. His readout put
him at z −25.02, inside spec 0114's wing, which has a lid over its ground
storey. Walking the line, it is false from z −20 to about −27 and true from
−30 out, so the stair's foot, the near shore and the first few metres of the
wade had no sky at all, and it snapped on somewhere out in the water where
the building stops.

**The weather was the building's.** The hour was already the layer's, which
is what `the_hour_is_the_layers_and_not_the_buildings` holds, but
`sky::which_sky` reads whichever day the building is on. So morning here
was clear, or overcast, or a storm, depending on nothing anybody standing in
it can see. He got the storm, and the control for the fix names it: with the
pin taken out the weather at that hour comes back `"storm"`.

An hour held with the weather left running is half a hold. A place that is
in daylight and stays an evening is one moment, and one moment with the
weather running through it is not one moment. `elysium::SKY` is `"clear"`
and `elysium::moment` is the two together, found the way every picture test
in this building already finds a sky it can hold against a file.

**And then it stood too still.** Held exactly, this was not a sky, it was a
picture of one: `Scene::backdrop` hangs it off the eye, so an hour that
never moves is a backdrop with nothing happening in it. Jake, 2026-12-22:
*in elysium the sky doesn't seem to move, clouds sun and moon are static*,
and on the hold itself, *lots since has changed, whatever purpose the pin
served is probably obsolete.*

Run on the building's clock instead, which was tried and rendered at six
hours before anything was decided, the place is a beach at 0.20 and 0.30 and
gone past 0.65, which are spec 0334's fault and the first of the three
above. A day here is twenty seconds, so that is not a sky that moves either,
it is all six of those inside twenty seconds for as long as anybody stands
there.

So the hour wanders instead. `elysium::WANDERS` is two hundredths of a day
either side of `EVENING`, which is what `sky::sun_up` leaves if the sun is
to stay an evening, and `CROSSES_IN` is half an hour of real time to cross
it, a triangle rather than a sine so it never slows to a stop at the turn.

**The cloud does not read that clock.** `sky::shell_turn` crosses the sky at
a rate in seconds rather than in days, so an hour slowed enough to hold an
evening holds the cloud still with it, and the cloud is the half of a static
sky anybody notices frame to frame. `draw_the_sky` turns the shell on
`since` itself, in every layer, and only the hour is Elysium's own.

**And it still did not move, twice over.** Jake walked it and said so. The
first cause was two calls where there is one shell: `draw_the_sky` turns the
deck's sheet and then the lumps standing on that sheet, and only the lumps
were moved onto `since`, so in Elysium the lumps crossed a sheet that stood
still. The crossing is one `let crossing` above the loop now and both read
it, per the rule that a number two places mean the same by is written once.

The second cause was the weather. `clear` is `cover: 0.0`, so every deck is
cut away to nothing and the shell turning under it carries no cloud
anywhere: the sky was being rotated and there was nothing in it. Measured at
the shore, twenty seconds apart, the worst-moving pixel in the sky changes
by 3 parts in 255 under `clear`, 9 with the sheet fixed, and 84 under
`fair`, where nearly a fifth of the sky moves by more than twelve. So
`elysium::SKY` is `"fair"`, which is weather crossing a sky rather than the
lid that `overcast` is or the storm that made this place look bare.

**And the weather picks the day, which picks the moon.** Moving from
`clear` to `fair` took the hour from day 16 of the roll to day 0, and
nothing ties the moon's own round to the roll that chooses a day's weather:
day 16 had the moon just over the horizon and day 0 has it half the sky
under the land, so a change about cloud put the moon out. Jake, at the same
shore: *the moon used to be in the sky here.* `moment` asks a day for its
weather and for a moon over the land, both ends of the wander included, and
`sky::under_where` is the one search that answers both. It lands on day 17,
with the moon from 0.21 to 0.05 over the horizon across the whole band.

**What is static up there on purpose**, and stays so. The dome itself is
`sky::sky_wash`, a smooth colour ramp with the sun's own gold quarter in it:
it is rebuilt from the clock every frame, so it tracks the hour, and
`Scene::backdrop` takes no transform at all because turning it would carry
the sunset away from the sun. And half of every deck stands by design, per
spec 0143: the cloud a sea brews sits over that sea, the cloud a front
brings crosses the world, and `half_turns` is nought for the first of those.

**And the sun did not reach him.** `noise::room_at` is the same building map
and has no fourth coordinate either, so asked where this stair comes down it
answered with that roofed storey: the sun's strength was nought and the
ambient was wound to `sky::indoors`. A shore in morning daylight lit as
though it were under a lid.

That one is fixed with a method here rather than by teaching `room_at` a
layer, because that map is also what picks a footstep and a room's voice,
and `Room::Field` is grass. What is being asked is only whether the sky gets
to you.

**Spec 0134 named four lists a layer governs.** Spec 0021's map in the
corner was the fifth, found the same morning. These are the sixth and the
seventh, and the pattern under all four is one sentence: a question written
before there was a second world asks the building and gets an answer about
the building.

**What this does not settle is whether it is bare.** Three faults were
making it dark and the dark was doing the complaining. What it looks like
lit is a shore, water, a ruin on the far side and pale hills behind, and
whether that is a paradise is Jake's and is still open below.

## On the ball, 2026-12-22

This place was a flat plan drawn in a round world's coordinates. Its ground
was a slab three hundred metres across that followed the eye, and round that
slab stood 56 hills at a fixed bearing, there to hide the slab's edge the
way the field's own ring once hid its plane's. Jake flew over it: *what is
this ring of solid grey and brown rectangle.* From four hundred metres up
that is exactly what they are, and from nine hundred the whole place is a
rectangle inside a fence.

**Spec 0195 already decided this once.** It made the world a ball and took
the field's plane away, and the ring with it, because a ball has no edge to
hide and its horizon is the curve. `field::hill_mesh` says so in as many
words and names this place as the one ring left. Keeping it was the
two-lists-of-one-thing fault wearing a different hat: every change to how
the field meets its horizon since has had to remember that Elysium does it
the old way. Jake: *put elysium on the ball. it buys everything, we do
tricks but we don't take cheap fixes. do the hard work.*

**What moved.** The drawn ground is `world::ground_mesh`, the same mesh the
field's sward is, at this place's own tile and depth. The ground that holds
you up is `patch`, twelve metres of tangent off `field::PATCH`, where it was
three hundred: on a ball 3183 metres in radius the old slab's corners stood
seven metres clear of the sand that is actually drawn, so walking out far
enough put you over the water on nothing.

**And everything on it leans with it**, per spec 0136's division, which the
field states: a building stands upright on the patch under it and everything
outdoors leans with the ground. `solid` is two lists now. `lying` is the
shores, the bed, the house, the porch and the colonnade, which go through
`world::laid`; `room` is the copy of spec 0064's room, which stays square.
`stops` is what the game collides and is the first laid and the second
upright.

**The drawn box is the collider's box and not a second account of it.**
`lying_at` takes the same `world::laid` the walk does and reads its position,
turn and size off it. The day those are written twice is the day the shore
you see and the shore you stand on come apart, which is the fault this
building has found under a dozen names.

## The sand is cut to the curve, 2026-12-22

What putting the place on the ball left was a seam. A slab 150 metres wide
laid as one box is tangent at its middle and leaves the sphere everywhere
else, so the near shore stood 0.88 of a metre clear of the ball at its
corners, the far one 1.10 and the bed 0.93.

**What that looked like.** The sand here stands 0.74 proud of the ball on
purpose, per `SAND_DOWN`, so that the ball never pokes up through the slab
you walk on. A step of a constant 0.74 reads as a raised beach, which is
what this is. One that runs from 0.74 at the middle to 1.63 at the corners
reads as a card standing on a sphere, and the wet strip along the water,
laid as its own 150-metre box, hung in the air at each end by the same
amount.

**Bedding it was the cheap fix.** Sinking a slab by half its own sag leaves
it buried at the middle and proud at the ends by half as much, which is a
smaller version of the same shape. Jake, on the ball work the day before:
*we do tricks but we don't take cheap fixes.* So the slab is cut instead.
`world::paving` returns the same box in equal pieces, each small enough that
`world::laid` fits it to the ball within an allowance, and the shores, the
bed, the wet strips and the colonnade's steps all go through it. The near
shore is five pieces now, the far one eighteen, the bed ten, each wet strip
five and each step three, and none of them stands more than five centimetres
clear of the ball.

**Why equal pieces and not a fixed size with a remainder.** One plane mesh
scaled to a piece draws every piece of that shore, so the sand's texture
runs the same way across all of them. A remainder piece would need its own
mesh and would wear the tiling differently.

**And they meet exactly.** Each piece is tangent at its own middle, so two
neighbours stand the same amount proud where they share an edge: the joint
is a crease and not a step, and there are no two exposed faces in one plane
to fight.

**The allowance is about the fault and not about the world.**
`elysium::SEAM_MOST` is five centimetres, and the piece size is worked out
from it and the radius, so the day the world changes size the sand is still
cut to something nobody can see.

**Ground is cut and a building is bedded.** That is spec 0136's division
spent a second time, and it is why this stops at the sand. Valhalla's hall
stays rigid and `valhalla::sill` fills the gap under it with a course of
stones that each ride their own spot, because a building's walls have to
stay square to one another. A shore owes nothing to anything.

**The colonnade's steps are cut too, and the reason they were not going to
be was wrong.** This section said first that they could not be: that steps
have to stay level with one another, so cutting them would put a kink in
every nosing. The cut does not fall that way. A step run 69 metres long and
14 deep is already inside one piece's reach across its depth, so the cut
falls along the run only and each piece carries all three steps at their
full depth. The nosings stay continuous, because neighbours are tangent at
their own middles and meet at the same height where they share an edge, and
three pieces to a step is a bend of 0.029 of a metre over 23. Jake asked for
the stylobate on the strength of the number and the number was the only true
part of what was written here.

What it was costing: the three steps stood 0.199, 0.192 and 0.185 clear of
the ball at their ends, which is the first step's rise running from 0.26 at
the middle of the colonnade to 0.46 at each end of it. `walk::STEP` is 0.42,
so the end of that run was a step you could not get up. Each column is laid
on its own spot and so follows the curve, which the platform did not, so the
end columns were standing in their own platform as well.

**And the water, which the cut turned up.** `blitzkit::water::Water` runs
its simulation on a flat grid and `Water::surface` hands back a flat sheet
drawn at the identity, so the lake was the one thing out here still on a
plane. That was hidden while the sand under it was a flat slab too, and
measuring it against the shore beside it afterwards gave 0.386 of a metre at
the water's own middle rising to 1.088 at its ends: a lake heaped up in the
air at both ends of a beach. Part of that was there before the cut, since
the sheet is tangent at the world's origin rather than at the place, and
part of it the cut made, since the sand came down and the water did not.

`elysium::sea_laid` carries the mesh onto the ball a vertex at a time,
turning each normal with it. It is bent here rather than in the engine: the
baths' pool and the garden's pond are a few metres across and a fraction of
a millimetre of sagitta apiece, and this is the only water in the project
big enough to know the world is round. The grid itself stays flat, which is
what the simulation wants and what every ripple in it is written in.

What this leaves is nothing of the kind out here. `lying` is spec 0136's
outdoor list, everything in it leans with the ground, and
`elysium::tests::nothing_lying_out_here_hangs_over_the_ball` asks the
question of all of it rather than of the boxes that were wrong. Anything
added out here that has to stay rigid belongs in `room`, which is the square
half.

## Acceptance criteria

Much of this is built now, so these name the tests that hold it. The ones
still marked unbuilt have no test yet and are what is left.

- Standing beside the glass, or looking at it from across the room, is not
  going through it. — `elysium::tests::standing_beside_it_is_not_going_through_it`
- Walking at it while it is what you are looking at
  does. — `tests::walking_at_the_sphere_takes_you_through_it`
- And walking straight at it with a hand on the mouse, which is how anybody
  would. — `tests::it_goes_through_walking_straight_at_it_while_drifting`
- The fold starts on the step you take at it, not when the plinth stops
  you. — `tests::the_fold_starts_on_the_step_and_not_on_the_plinth`
- And it survives a frame that goes the wrong way, which is what a body
  jittering against the plinth
  does. — `tests::the_crossing_survives_a_frame_of_jitter`
- Once started it finishes on its own, with nothing held
  down. — `tests::walking_into_it_takes_you_with_nothing_held_down`
- The room swaps at the top of the fold, with the frame
  covered. — `tests::the_room_swaps_behind_the_black`
- And having swapped it lets you walk on: one press of forward crosses once,
  keeps carrying you, and reaches the stair. It used to cross thirteen times
  in twenty seconds, and it used to stop you dead on arrival with the key
  still down. — `tests::one_walk_at_the_glass_crosses_once`
- The glass winds from a mirror into a lens on the way
  across. — `elysium::tests::the_glass_turns_from_a_mirror_into_a_lens`
- And is black before that lens bends hard enough to gather the room behind
  it into a picture, while the frame itself is still mostly
  open. — `elysium::tests::it_is_black_before_it_gathers_the_room`
- And the frame is wholly black across every frame the swap can land on, at
  any rate down to twenty a second, without being black for the whole
  crossing. — `elysium::tests::the_swap_is_in_the_dark_whatever_frame_it_lands_on`
- And the dark lifts slower than it fell, since the swell and the bend are
  behind your head on the way out and the lift is the only gesture that half
  has. — `elysium::tests::the_dark_lifts_slower_than_it_fell`
- And is its own tint at rest, so none of this dims spec 0064's
  room. — `elysium::tests::the_glass_is_itself_until_you_walk_into_it`
- The way back is the way in read backwards, so nobody can be stranded
  there. — `elysium::tests::the_glass_takes_you_through_and_back`
- The sun is up over it, whatever hour the building is at, and since
  spec 0334 it is low and going down, the whole way across the
  wander. — `elysium::tests::the_sun_over_elysium_is_low_and_is_up_the_whole_way_across`
- Spec 0334's wheat grows on everything here but the water, the
  building's own floor and the ruin's
  steps. — `elysium::tests::nothing_grows_in_the_water_or_through_the_floor`
- And it is a crop on the far shore seen from the near one, which is
  the view this place is always arrived
  at. — `elysium::tests::the_far_shore_is_a_crop_from_the_near_one`
- Thinning with distance, so the frame fits, and never in steps, so no
  ground grows a crop while you watch
  it. — `elysium::tests::the_crop_thins_with_distance_and_never_in_steps`
- A body walks spec 0334's lane from the water to the door, which the
  ruin's own fallen columns stopped it
  doing. — `elysium::tests::the_lane_is_walked_from_the_water_to_the_door`
- The doorway at the end of it is the way out and the wall beside it is
  a wall. — `elysium::tests::only_the_doorway_takes_you_home`
- And walking into it really does land you there, which is the wiring
  and not the
  arithmetic. — `tests::the_door_at_the_end_of_the_lane_puts_you_back_at_the_ball`
- A crossing puts you clear of the glass you came out of and looking
  at the stair, in both rooms. —
  `elysium::tests::a_crossing_leaves_you_clear_of_the_glass_and_facing_the_stair`
- The roof's two slopes arrive at one ridge over both eaves, and each
  end of the house is shut. —
  `elysium::tests::the_roof_meets_on_a_ridge_and_both_ends_are_shut`
- The leaf stands inside the opening it swings into, and the door is
  read by three values rather than one. —
  `elysium::tests::the_leaf_stands_in_the_opening_and_is_dark_against_the_light`
- Elysium is walked on its own ground rather than on whatever the
  building has at that point. —
  `noise::tests::elysium_is_walked_on_its_own_ground`
- A cypress is rough round its own girth and not only up its height,
  and the three kinds are three. —
  `elysium::tests::a_cypress_is_rough_round_as_well_as_up`
- The porch frames the door rather than filling it, and the light in it
  glows rather than waiting for a sun. —
  `elysium::tests::the_porch_frames_the_door_rather_than_filling_it`
- The cypresses stand off the lane they
  line. — `elysium::tests::the_cypresses_stand_off_the_lane`
- And that hour is the layer's, so the building's clock does not carry
  it off, and so is the weather at it, which the hour alone never held.
  It moves all the same, and never leaves its evening.
  — `tests::elysiums_hour_moves_and_stays_an_evening`
- It crosses its band at one rate and comes back rather than jumping.
  — `elysium::tests::the_evening_crosses_at_one_rate`
- The sun is low and up the whole way across, which is the two faults
  that bought the band. — `elysium::tests::the_sun_over_elysium_is_low_and_is_up_the_whole_way_across`
- The weather here has cloud in it to cross, which `clear` did
  not. — `elysium::tests::the_sky_here_has_cloud_in_it_to_cross`
- The moon is over the land the whole way across the
  band. — `elysium::tests::the_moon_over_elysium_is_up_the_whole_way_across`
- The sky is drawn where you arrive, and the sun and its fill reach you
  there, neither of which held while the building's own room map was
  answering for a place on another layer.
  — `tests::the_sky_is_drawn_where_you_arrive_in_elysium`
- You cross water to reach the garden, and cannot walk round
  it. — `elysium::tests::the_water_is_crossed_and_not_skirted`
- Crossing slows you to a wade the way the baths
  do. — `elysium::tests::the_crossing_is_waded_at_the_baths_own_pace`
- The crossing is about twenty seconds of wading, walked from the stair's
  foot to the garden. — `elysium::tests::the_crossing_takes_about_twenty_seconds`
- The stair comes down on the near shore and not in the
  water. — `elysium::tests::the_stair_comes_down_on_the_near_shore`
- Nothing lying out here hangs over the ball it is laid
  on. — `elysium::tests::nothing_lying_out_here_hangs_over_the_ball`
- And the shore that is drawn is cut into the pieces that stop
  you. — `elysium::tests::the_drawn_shore_is_cut_into_the_boxes_that_stop_you`
- The water lies on the ball and not on a
  plane. — `elysium::tests::the_water_lies_on_the_ball_and_not_on_a_plane`
- The field is not here at all, being on another layer, so nothing it
  sows can land here. — `tests::only_the_sphere_changes_the_layer`
- The colonnade stands across the way in, on dry
  ground. — `elysium::tests::the_colonnade_stands_across_the_way_in_on_dry_ground`
- It reads as a ruin rather than as a pattern of
  gaps. — `elysium::tests::the_colonnade_is_a_ruin_and_not_a_pattern`
- Its second row is down in different places from its first, so the gaps
  have something behind them. — `elysium::tests::you_cannot_see_through_both_rows_at_once`

- The way in is the sphere, and nothing else in the building opens
  it. — `elysium::tests::only_the_sphere_lets_you_in`
- Coming through leaves you with the stair in front of
  you. — `elysium::tests::the_stair_is_ahead_of_you_on_the_far_side`
- The stair goes down to the nook on one side of it and to here on the
  other, and it is one stair. — `elysium::tests::the_same_stair_has_two_bottoms`
- The garden is in sight from the head of the stair, with the water between
  you and it. — `elysium::tests::you_see_it_across_the_water_from_the_top`

- Nothing of this place is drawn in the
  building. — `tests::neither_place_can_see_the_other`
- And nothing of the building here. — `tests::nothing_on_another_layer_is_drawn`,
  which is spec 0134's
- There is nobody in it. — `tests::nobody_is_in_it`

**Those three are in `main.rs` and not in `elysium.rs`**, where this spec
first put them, because each needs a frame: the question is what a scene
holds, which wants the game and a renderer.

**And each reads a colour rather than a position.** The first go at the
colonnade counted instances inside its own boxes and found two of them on
the arcade's layer, which is not a leak: those are the arcade's own field,
standing at coordinates the two places have shared since spec 0134 made
the separation a fourth coordinate rather than six hundred metres. What is
being asked is whose thing is in the frame, and `aim::RUIN` and
`aim::COATS` are palettes nothing else in the building wears.

Where somebody is standing is `people::doing` over a round, offset per
round and then moved apart, so a test that worked out a position again
would be a second account of that. A coat in the frame is somebody in the
frame wherever they are standing. A palette invented for Elysium later
would walk past it, which is the limit of what a colour can say.

### Verified by hand

Neither of these is answered. They are what the status does not cover: the
place is built and held, and whether it is worth walking to is Jake's.

- **Whether it reads as somewhere else within a second of arriving**, which
  is the only thing that decides whether it is a second garden or a second
  paradise.
- **Whether going through a sphere reads as going anywhere**, or as a screen
  wipe with a glass ball in front of it.

## Out of scope

**Telling anybody it is there.** No sign, no line on the site, no bridge on
the horizon. Valhalla is the announced prize and carries that for both.

**A second trail.** Five more deeds is the trail again with the numbers
changed.

**Anything in the sky but the sky.** The aurora is spec 0056's parked
question and parking it was right; this spec gives a second sky a place to
exist and does not paint anything on it.

## The rails on the turned stair, 2026-12-21

Jake, standing on the shore looking back up the stair: *the rails here
go the wrong way.*

They did. This room is drawn twice off one list of pieces, and the
second copy stands end for end: `glass::draw` carries that as a
rotation on every transform it makes, through its `moved` closure.
Everything in the room is a box or a turned shaft, which is its own
half turn already, so `moved` was enough for all of it. The two
exceptions are the string and the handrail, which lie on the stair's
rake and so have a rotation of their own, and both set that rotation
instead of adding it. On the turned copy they threw the room's half
turn away and climbed against their own stair, past balusters and
newels that only ever scale and so stood right.

Here since 2026-11-23, which is as long as there has been a second
copy, and seen now because the copy is a place you arrive at from the
shore rather than one you walk down into.

The rake and the turn have come out of `draw` into `glass::raked`,
because what was wrong was a turn that nothing but a picture could
see. Its test asks the newels, which are boxes that `Placed::of`
carries with no rotation at all, so the line between their two middles
is an answer arrived at another way.

Its criterion: a board on the rake lies along the stair it is on, in
the room and in its turned copy, by
`glass::tests::a_board_on_the_rake_climbs_the_stair_it_is_on`.

## The wing's borrowed walls, 2026-12-21

Jake, on the sand a few minutes later: *the building from the elysium
side is floating.*

The wing has three walls and is right to have three. Its north face is
the nook's wall and its east face north of the gallery is the
gallery's, so `glass::wing_walls` leaves both out; a second box in
either place is two surfaces in one plane, which is the fault this
building has found seven times.

Here there is no nook and no gallery. What was a shared wall was a
hole, and the storey above stood on air along its whole north edge and
most of its east one.

So `glass::borrowed_walls` builds the two faces that only exist because
of what stands next to them, and only this side draws them. The one
thing it must not do is wall the way out: the flight comes down heading
north and that is the arrival. A jamb either side of it and the bay
open to the soffit, which is a building you walk out of rather than a
doorway cut in a slab.

Its criterion: the storey above comes down on something at every step
round its own footprint, bar the bay, by
`glass::tests::the_storey_above_comes_down_on_something_all_the_way_round`.

## Four pictures of it, 2026-12-22

Nothing in `tests/rooms` has ever stood out here. There are 78 references
and the only one with Elysium in its name is `glass.png`, which is the
glass room on the arcade's side of the sphere. In one evening this place
had its ground cut to the curve, its lake bent onto the ball and its crop
rebuilt, and the whole picture set could not have noticed any of it.
Everything was caught by arithmetic tests or by Jake walking it.

`looks_right_on_layer` is `looks_right` through `standing_on_layer`, which
already existed for spec 0134's tests. Four shots:

`elysium-crossing` is the view off the stair, which is the one this place
is always first seen from: water, crop on both banks, the colonnade across
the way in, the house and the cypresses behind it.

`elysium-crop` stands in the wheat on the far shore. What an ear is shaped
like and whether two stands take the same gold are a look, and the
arithmetic tests beside it can only ask where the stands are and how many.
The hedge Jake saw would have passed every one of them.

`elysium-colonnade` is close enough that the steps are in frame. They are
four slabs 69 metres long, cut to the curve the same day, which took the
first step's rise at each end of the run from 0.46 down to 0.26. Nothing
in the set stood near enough to see a step.

`elysium-afar` is from 45 metres up, which is where the ring of hills was
found and where the curve reads.

### What the fourth one says

From up there this place is a flat mauve plain with a teal rectangle on
it. The sand has no texture at that range, the water tiles visibly, and
the crop is gone entirely: it is grown within `elysium::WHEAT_REACH` of
the eye, which is a hundred metres, and that camera is 118 from the near
shore. The curve reads, which was the shot's job, and the rest of it is a
diorama on a table. Written down rather than fixed, because a reference
records what is there and this one now does.

Jake, the next day: *do the elysium flat plain thing*. Spec 0343 takes
the plain and the diorama. The ball wears a field's picture instead of
the shore's sand, laid in the world's own map rather than round the
ball's rings, and the far country has cypresses standing in it out to
640 metres.

And spec 0344 takes the third, the same day: *do the water next*. A
mirror hangs in the crossing and the water gives its picture back by the
angle you look at it, so the rectangle is the sky, the colonnade and the
pavilion broken up by the chop. All three of what this reference wrote
down are answered.

### Criteria

- The crossing, the crop, the colonnade and the whole place are each held
  against a picture: `tests::elysium_is_drawn_from_the_stair`,
  `tests::the_crop_is_drawn_from_inside_it`,
  `tests::the_colonnade_is_drawn_from_the_water`,
  `tests::elysium_is_drawn_from_above`.
