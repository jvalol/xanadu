# 0136 A world that curves

**Status:** built and running. The flag flipped on 2026-11-30 and the ball
is what you get without `--flat`; the round picture references went in with
spec 0177. Two things in here are still Jake's: what the distance holds in
place of the ring this dropped, and another way into the building on the
face you arrive at coming round the far side.

**Date:** 2026-11-28

## Goal

The ground is the surface of a sphere. Walk straight out of the garden for
long enough and you arrive at the building again, from the other side, and
it wants another way in round there. Fly high enough and it reads as a ball.

Jake, 2026-11-28, flagging it mid-session on the bridge so it would not be
lost rather than to start it: *maybe not now but something to think about
and i don't want to forget, but i think it would be a lot of work and
deserves its own dedicated attention.*

## The fault it answers

The same one spec 0134 was written for. The field is unbounded on purpose
and says so: *a region cannot help being a region. This is not one: if
nothing of the building is under your feet, the field is, and there is
nowhere left for an edge to be.* Spec 0133's Elysium is a hundred and fifty
metres of box, and a box has an edge, so every three dimensional remedy is
the same compromise at a different size.

0134 answered it with a fourth coordinate. This answers it by removing the
edge instead: a closed surface has no outside to walk into. The two are not
rivals. Layers let two worlds share three coordinates; this decides the
shape of one of them.

## Why not the other two shapes

**Wrapping is not this.** A wrapped world keeps the ground flat and stitches
the far edge to the near one, so walking out brings you back the way
Asteroids does. On foot it is indistinguishable from a globe. It costs
nothing: no change to gravity, to colliders, to the walk code or to any box
in the building. And it can never read as a ball from the air, however high
you go, because it is a flat plane repeating. That is half the goal, so it
fails.

**And not a wrapped ground with a globe drawn above it.** Walk on a stitched
plane, and once you are high enough in fly mode draw the same field as a
sphere. It delivers both asks cheaply and the handover is the whole design.
Jake, offered it: *i don't like the third option.*

## What Jake settled

Two decisions, both on 2026-11-28, and everything below follows from them.

**Things that need level ground get a base.** *The ground can curve and the
building or anything else that needs level ground can have a rock base added
like the base of the rainbow bridge.* The idiom is already in the building:
spec 0117's ballast is earth and granite thrown up round the bridge's foot
so the deck has something to spring from. A plinth is how a real building
sits on ground that is not flat, and it is what absorbs the curve under a
footprint.

**And the bridge leans.** *The bridge can lean with the ground.* This is the
decision that sets the radius free, and the section below says why.

## The radius, which is the one number left

Three pieces of arithmetic decide everything, with `R` the radius and `d` a
distance along the surface:

- the drop of the surface over `d` is about `d² / 2R`, which is what a base
  has to hide;
- the horizon from eye height `e` is about `√(2Re)`, and `EYE` is 1.55;
- the turn in the direction of up over `d` is `d / R` radians, which is what
  a structure longer than a footprint has to answer.

You walk at 4.2 metres a second and run at twice that, per `SPEED` and
`RUNS` in `main`, so a lap is the circumference over 8.4.

| Lap | Radius | Horizon | Drop across the 16 m garden | Drop under the 100 m bridge | Up turns over the bridge | Lap at a run |
| --- | --- | --- | --- | --- | --- | --- |
| 2 km | 318 m | 31 m | 0.40 m | 15.7 m | 18.0° | 4 min |
| 5 km | 796 m | 50 m | 0.16 m | 6.3 m | 7.2° | 10 min |
| 10 km | 1.6 km | 70 m | 0.08 m | 3.1 m | 3.6° | 20 min |
| 20 km | 3.2 km | 99 m | 0.05 m | 1.6 m | 1.8° | 40 min |

**The bridge was what put a floor under the radius, and leaning took it
away.** A plinth levels a footprint. It cannot help a hundred metre
structure whose two ends disagree about which way is up: at a two kilometre
lap the bridge crosses eighteen degrees of the planet, and built as it
stands you would arrive on a landing tilted eighteen degrees out of local
vertical. A bridge that leans is built in the surface's own frame and the
question does not arise.

**The close horizon is the feature and not the cost.** At the small end you
walk away from the arcade, watch it sink behind the curve, and see it rise
again ahead of you. That proves the world is round from the ground, without
flying at all, and it is a better demonstration than the view from altitude.

**Two kilometres.** Jake, 2026-11-28: *let's start with 2km, and write it
in a way that changing that value is cheap.* So the horizon on foot is
thirty one metres, the ground falls forty centimetres across the garden, and
a lap is four minutes at a run.

**Twenty kilometres, 2026-12-04.** Jake, having read a table measured
against this building rather than against the arithmetic: *20km it is.* The
horizon on foot is ninety nine metres, the ground falls four centimetres
across the garden, and a lap is forty minutes at a run.

**The village is what set the floor.** Its street is eighty one metres out
and flat on the ground, so under a thirteen kilometre lap its feet are
below the horizon from the door and what you see is roofs standing on
nothing. The pond went under at four kilometres and the bridge's foot at
three. At the two kilometres this spec started on, every one of them was
under: the close horizon was a feature of a world with nothing in it, and
by the time anything had been built around the building it had become a
wall. The bridge's top and Valhalla are twenty six metres up and clear any
world there is.

**And the forty centimetres that were the reason are gone either way.** The
drop across the garden is under five centimetres at any lap that lets the
village stand up, so feeling the curve underfoot and seeing your own
neighbours on it were never both on offer. What replaces the feature is the
horizon itself, which at ninety nine metres covers `bridge::RUN` almost
exactly: the bridge is now the thing the horizon is fitted to.

**What it cost, said plainly.** Spec 0166's land scales with the world, so
the tallest ground on this seed is 105 metres and a range runs 1.7
kilometres: hills, not the Rockies that spec's own numbers were tuned for
at `--radius 213451`. Spec 0157's tie between cloud and land lost half its
margin, 49 per cent of open sky over land against a control of 41 where it
had been 57 against 41, because `land::homed` covered close to a quarter of
the two kilometre world and covers a quarter of a per cent of this one. And
`world::RINGS_LEAST` now sits exactly at its own ask of two to three
segments across the horizon rather than comfortably above it, since the
horizon grows as the root of the radius and a segment grows straight with
it. A longer lap than this wants more rings than the floor gives.

**Cheap is not the same as held in one place.** `world::AROUND` is the only
measurement in that module and everything else is asked of it, which a test
holds by reading the module's own source. On its own that is a constant
nobody has tried another value for, so every property in there is run at
four circumferences rather than at this one.

## What survives the change

More than it looks, and this is worth saying before the next section.

**The bridge's own profile.** `bridge::high(along)` and
`bridge::pitch(along)` are a function of how far along you are, returning a
height. That pair is already in surface coordinates rather than world ones,
so it maps onto a sphere untouched. So do the kerb's spans, the rainbow and
everything else spec 0118 put on the deck.

**Every mesh built through `MeshData::surface`.** It takes a closure from
two parameters to a position, so a mesh moves onto the sphere by composing
one function rather than by editing each mesh.

**The collision test.** `Obb` exists, per the engine's spec 0035, and the
note on it says the static world is made of `Aabb`s *read as these with no
rotation, so a block against a wall and a block against a block are the same
test.* The test already handles turned boxes.

**Gravity.** The engine's `physics::step` takes it as a `Vec3` and not a
constant, so a radial field needs no signature changed.

## What has to change

**`xanadu/src/walk.rs` needs nothing, which is not what this spec said
first.** It looked like the heart of the work, on the grounds that it falls
along `Vec3::NEG_Y`. Read properly on 2026-11-28, every height in it is an
offset or a comparison against a box it was handed and every x and z is a
difference or a clamp, so it has no idea where it is. Hand it a scene in a
frame whose up is `+Y` and it is correct in that frame, which is exactly
what walking in a tangent frame that follows you asks of it.

So the plan is not to teach it a local up. It is to put it in a local
frame: level ground under your feet, the frame re-centred on you, the scene
expressed in it. `walk::tests::walking_does_not_depend_on_where_the_scene_stands`
holds the property that makes this possible, so a later hand cannot take it
away by reaching for an absolute.

**It is not exact under a move, and the reason is worth knowing.** The same
walk with the scene shifted ends about a centimetre and a half along from
where it ends at the origin. That is not float error: at a ten metre shift
it is 0.0158 and at a thousand it is 0.0146. A step is climbed whole in one
frame, so a hair of difference moves which frame that is. The bound held is
one frame's walk, flat at any offset, since an absolute creeping in would
grow with the shift instead.

## A flag while it is built, 2026-11-29

Jake, having flown up twice and found a flat field: *it still doesn't read
as a sphere when flying high above.* It did not, because the ground was
still a level slab and nothing called `world` at all.

Drawn as a ball it reads at once, and that took three lines. What the same
picture showed is the rest of the work: the village, the bridge and every
tree are still at flat coordinates with `y` near nought, so once the ground
fell away beneath them they hung in the air, and nine picture tests failed
and were right to.

**So the ground is round behind a flag.** `world::ROUND`. While it is false
`placed` gives back what it is handed, `stands_at` is no turn at all, and
the ground is the quad that follows you. This building has 801 mentions of
`Aabb` and 73 callers of `Room::solid`: converted in one sitting that is a
tree nobody can test, and converted one module at a time with the ground
already curved it is a fortnight of things floating over it. Behind the flag
each site moves onto the map as a no-op that can be committed green, and the
flip is one line.

**Which makes the module's own tests read the maths and not the flag.**
`placed` short-circuiting would have turned every property in there into a
claim about the identity function, so the arithmetic is `placed_on_the_ball`
and its neighbours, which the tests call, and the dispatching pair decides
whether the building uses it yet. The flag's own claim is held too: while it
is false, nothing moves.

**The field's scatter is on it, 2026-11-29.** The first module moved.
Everything out there is given a flat spot and a spin about its own upright,
and `field::rooted` is the one place that turns those two into a place on
the ground and a lean to match. The trees' limbs and sprigs come off
`field::stands`, which now reads `rooted`, so a tree is placed once and all
of it follows. The litter is lifted along the ground's own up rather than
the world's, which is the sort of thing that reads as right until you are
standing on the far side.

Checked by flipping the flag and looking, which is what makes it worth
having: with the ground round, the trees follow the curve over the horizon
and the village and the bridge hang above it, because those are not
converted yet.

**And its colliders, the same day.** A trunk out at this field's reach
leans about twenty nine degrees once the ground is round, and the upright
box that holds a leaning trunk is four times too wide to walk past, so what
stops you has to be the turned box itself. `field::solid_turned` is the one
account of the field's boxes and the walk is handed it; the flat reading is
what tests asking about a floor plan want, and the game stopped wanting it
that day.

The tour's planner keeps square boxes on purpose. Planning a way is a
question about a floor plan, it lays the building out flat and walks a grid
over it, and a lean of a few degrees out in the field is nothing to it.

**The village rides, 2026-11-29.** The first cluster, and it moves the
other way from the field. A tree is its own thing on its own spot and leans
with the ground under it; a street is not. Its cabins are level with each
other, its well is level with its trough, and a village whose far end leaned
away from its near one would not be a village. So the whole of it is carried
by where it stands, through `village::rides`, which takes the transform a
draw site already had and gives back the same thing carried. What answers
for the ground falling away under its edges is a base, which is the idiom
Jake named and the bridge's foot already uses.

That is the plinth, in code, and `world::riding` is where it lives so the
bridge, Valhalla and the steading can each ride the same way.

Thirty six draw sites and the colliders, checked by flipping the flag and
flying over it rather than by the tests, since every one of them is a no-op
while flat. A site left behind would hang in the air beside the ones that
moved, which is a thing you can see at a glance and a thing no test here
could have told me.

**The bridge leans, 2026-11-29.** The piece this spec was reshaped around,
and it moves a third way again. The field's trees each lean on their own
spot; the village rides as one rigid thing; the bridge does both at once.
Its deck is a hundred metres long and leans station by station, because a
cluster that size would have its far end pointing eighteen degrees away
from local up. Its landing is ten by seven, is level with itself, and rides
from `top`.

**And the chart happens to be exact along it.** The deck runs very nearly
along a radius of the map's own chart, and an azimuthal equidistant chart
keeps distance along a radius exactly, so a station a hundred metres out is
a hundred metres of ground. What it gives up is tangential: the deck's six
metre width compresses about three per cent at the far end, which is
eighteen centimetres and is not visible.

`MeshData::surface` earned its place here. The kerbs and the bank are built
from closures, so each bends by composing one function and `surface` works
their normals out of the bent shape rather than needing them turned
afterwards. The deck's ribbon builds its vertices directly, so that one
turns its own normals: left in the world's frame the far half of the deck
shades as though it lay flat and is lit from under.

**The gate rides with the landing, 2026-11-29.** Not with an anchor of its
own: its wall and its frame are built off `bridge::top`, so it is part of
that cluster and standing it anywhere else would open a seam between the
gate and the thing it is set in.

Its leaves were the one site a textual sweep could not find. Every other
draw in this building writes `&Transform::at(...)` at the push; the leaves
build theirs in a closure and call it four times, so the wrap goes on the
closure. Worth saying because the next cluster will have one of these too,
and what finds it is reading the function rather than trusting the sweep.

**And Valhalla with it, 2026-11-29.** Same cluster, same anchor: its own
`at` is `bridge::top` with three offsets taken off it, so the hall, the
landing and the gate are one thing standing at the end of a bridge that
leans.

Worth recording that the floating slab in every picture of this work so far
was Valhalla's hall and was read as the steading twice. Unconverted, it sat
at its flat position while the bridge moved out from under it, which is
exactly what a thing left behind looks like and is why the flyover is the
check: it told the truth, and the name put on it did not.

**The pond lies in the ground, 2026-11-29.** The one that is neither a
scatter nor a plinth. Water follows the ground it is in, so thirty metres of
pond genuinely dips about a metre and a half across once the world is round,
and its bank, its bed and its surface all follow. Making it ride rigidly
would have been a saucer of water held level above a hollow.

Its islands and its rim stones are a scatter, each on its own ground. Its
ducks ride, each from where it floats: a duck's neck has to stay on its
body and its bill on its head, so its four parts are carried together
rather than each being put on the ground it is over.

The engine's heightfield is a flat grid by construction and knows nothing of
a round world, so `pond::water_mesh` is where what it hands back stops being
flat. The water stands where the physics put it, which is a height above
the pond's own bed, and carrying that is a separate question about where the
bed is: the two compose.

**And the square list is just the building now.** The `mut` came off
`standing_on`'s upright list the day the pond moved, which is the
conversion saying it is done: nothing outdoors is added to it any more.

**The runestone rides, 2026-11-29.** Its carving is built in the stone's
own unit space and its mound is heaped against its foot, so placing any of
them on the ground separately would take the words off the rock. One
anchor, the stone, and the mound, the rubble, the carving and the slab all
carried from it.

**And the steading was never its own thing.** It was on the list of what
was left and is spec 0056's longhouse group, drawn by `draw_valhalla` and
converted with it. What put it on the list was the same misreading that
called Valhalla's floating hall the steading twice: a name applied to a
shape in a picture rather than looked up.

**The people ride, 2026-11-29.** Every part of a figure is worked out from
where they stand: the torso up from the feet, the knee off the hip, the hand
off the wrist. So the whole of one is carried together from `at`, or a
villager out past the horizon has their head where their shoulders used to
be. Nineteen sites inside one closure.

## What had to change before the flag flipped

**The film's own moon, 2026-12-01.** Spec 0138 put the moon at a place on a
ring and then gave it a month, and the clip's one outdoor shot was composed
around a moon that did neither. Parallax pushes a body toward the horizon, as
much as twenty-five degrees from the ground at 2.4 planet radii, so the shot
that looked west at a moon well up now looks at one on the skyline; and the
ring leans further than it did, so the beat that looks at the moon points
through a wall. `tour::tests::the_clip_looks_at_the_moon` and
`tour::tests::every_look_in_the_clip_has_something_to_look_at` both fail with
the flag on and pass with it off.

Jake kept the ring where its own reasons put it rather than moving the world
to suit one shot. What is left is the film's own hour and the bearing of that
beat, which are questions about the clip and belong with the round pictures
rather than with the moon.

And two pictures join those: `tests::the_moon_is_drawn`, whose reference held
on both worlds until the moon had parallax, and `tests::the_readout_is_drawn`,
whose sky changed when the sun stopped being turned down for the hour.


**The field's ground is a patch you stand on, 2026-11-29.** It was one
level slab 320 metres across, which is right for a plane that goes on for
ever and absurd under a ball 318 metres in radius: its corners would stand
forty metres clear of the ground. Round, it is twelve metres of tangent
patch carried with you and turned to local up, which is what the turned-box
work was for.

Twelve because the error on a patch is the distance squared over twice the
radius, and everything that reads this one reads it within a couple of
metres of its middle: the body is at the centre, the step probe reaches a
body's length ahead and the sweep a frame's walk. There it is under a
centimetre off. At its own corner it is twenty two, which nothing stands
on. And it follows rather than snapping, since the drawn ground is the ball
itself now and a patch that jumped four metres would take its own height
with it.

**Checked by walking with the flag on**, which is the only way the round
path can be: a body dropped half a metre over the field falls to the
surface inside a second and stays within two centimetres of it through four
seconds of walking. What a test can hold while the flag is false is the
other half of the claim, that the patch is the same ground the slab
was. — `field::tests::the_patch_you_stand_on_is_the_ground_you_stood_on`

**The far range goes, 2026-11-29.** `field::horizon` is a ring of hills and
towers stood round the eye at about a hundred and forty seven metres. It is
a device for a plane that goes on for ever: the plane has to end somewhere
and a ring of hills is what hides the edge. A world two kilometres round
has no such edge and no such distance. The horizon on foot is thirty one
metres and that ring stands at twenty six degrees of the planet, so those
hills would loom over the curve from a quarter of the way round it.

So when the world is round the field draws no far range, and the curve is
the horizon, which is what a small planet looks like.

**The sky dome was not left alone after all, 2026-11-30.** This said it
would be: it is drawn round the eye, which is where a sky is wherever you
stand, and a sphere does not change that. What a sphere does change is how
much of it you can see. The dome stopped a fifth of a quarter turn below
level, which is plenty while ground fills every direction under you, and on
a round world you see past the limb: 43 degrees under level at 120 metres
up and 64 at 400. Jake flew over the village and found a black wedge the
size of the sky, which was the clear colour showing through the gap between
the dome's rim and the world's edge.

So it is a sphere. `sky::SKIRT` is the whole way round and
`garden::QUARTERS` is two, which gives every direction from the apex to the
nadir a radius of its own on the picture. Both of the cheaper answers are
visible from the air and Jake named each of them in turn: held at the rim,
every direction below it shares one ring of texels and the underside is a
radial smear, *the sky looks stretched*; folded about the rim, the lower
half is the picture mirrored, *the clouds are symmetrical from top to
bottom*.

What it costs is that the sky you can see from the ground went from the
picture's whole inscribed circle to the inner quarter of it. Paid back by
doubling `SKY` to 2048 and every octave side in `clouds` with it, so a
cloud overhead is the size and the sharpness it was. That is 285 MB of
resident memory, 2.70 GB to 2.99 GB, and 0.19 seconds on a 2.4 second
picture run. **Handed back the same day** by spec 0066's one field and a
cut: four sky textures became one and the game sits at 2.70 GB again. The straight-down pole is the apex's old wedge at the other
end and is exempted rather than fixed, since the sky hangs off the eye and
the direction under it is the ground under your feet from any height.

**Undecided, and Jake's: what the distance holds instead.** Dropping the
ring is right rather than finished. A world this size could have real
mountains at fixed places on it, seen over the curve as you approach and
sinking behind it as you leave, which is a different and better thing than
a ring that follows you. That is a piece of work, not a constant.

**A level floor carried onto the ground is a ramp to whoever stands on
it, 2026-11-29.** Valhalla rides the ground rigidly from one anchor at the
bridge's top, which is the plinth idiom and is right: the hall is level and
stays level, and its boxes keep their places exactly. What that leaves is
that the walker's frame is the ground's and the hall's is not. Eighteen
metres from the anchor the two are three degrees apart, so in the frame the
walk works in, the hall's floor is a slope, and `walk` lets you ride over
anything low on a slope: `rides` is `RIDES + RAMPS * away` and a kerb a
metre off has to clear more than half a metre to stop you. The fire's kerb
stops you flat and not round at one of three places along it.

A body standing still does not slide, which was the first guess and was
measured at two millimetres over six seconds, so it is not gravity pulling
along the floor. It is the step allowance reading a level floor as a ramp.

**So the frame is whatever you are standing on.** Jake, 2026-11-29, asked:
*the frame should be whatever you're standing on.* `world::walked` drops a
ray from a step over your feet to a step under them, and the frame is the
up of the nearest thing it finds; where that is nothing, which is anybody
falling, it is the ground's. Its own up and not its own turn, since a box
carries a yaw as well and spinning the scene about your own up changes
nothing you can walk into and every number on the way through.

That took the flip from twenty six failures to eighteen: valhalla's fire
and eight of `main`'s own.

**And it found one, which is the side of a leaning box read as a floor.**
Turning the frame cost `bridge::tests::the_parapet_stops_you_at_the_far_
edge` at first: the body climbed the landing's rail, going from 26.01 to
26.62 in one frame, which is `RAIL_UP` exactly, and then walked off the far
side.

The ramp allowance was the first guess and it was wrong. `rides` hands out
0.37 of free height to a box you are touching, and `RAIL_UP` is 0.62, so
`in_the_way` keeps the parapet. Checked by making the allowance stop at the
foot of anything standing on your own floor and watching nothing change.

What does it is `standing_at`. A turned box stands a little inside its own
upright bounds, so a ray dropped at a spot a hair outside its near face
comes down that face and meets it partway, and the first surface a ray
meets was read as a top to stand on. The parapet leans two thirds of a
degree against the frame of whoever is in front of it, the step probe
landed a millimetre off its face, and the ray entered at 0.354, which is
inside a step where the real top at 0.603 is not. Asked in the box's own
frame, where the top face is the one at `half.y` and nothing else is, the
parapet holds. So does the pond's lip, which was the same fault and is the
one failure that had survived every frame
change. — `walk::tests::a_leaning_wall_is_not_a_floor`

That took the flip to sixteen.

**And `main`'s own went from nineteen to six, 2026-11-29.** Most of them
were one fault in two halves: a test that sets `one.at` to a flat spot and
then reads `one.at.y` back as a height, so a camera twenty six metres up
the deck read as twenty seven under it. Placed at the door and flattened at
every read, they hold.

The one that was not a test fault is `Arcade::pace`. It asked
`elysium::wading`, `spa::pace` and `bridge::carries` with a world position
and a world facing, and all three are questions about the building: which
water you are standing in, which room's floor you are on, which way along
the bridge you are pointed. Out at the top of the climb that read as a
fifth off the pace.

**And the wish was level against the world and not against the floor,
2026-11-29.** Everything that walks works out where it wants to go in
world terms and levels it against the world's own `y`, which out where the
ground has turned is not level at all: at the top of Bifröst the two are
eighteen degrees apart, so a tenth of the wish arrived as height.
`walk_turned` reads how far you got along the floor against how far you
asked for in all, found it short every frame, and took that for something
in the way. The climb fired a step a hundred and eighty two times out of a
hundred and eighty two and ran half as long again as the pace it was
given. `world::walked` lays the wish flat in the frame it is about to walk
in, at the pace it came in at, since you walk at your own speed along the
ground you are on.

**The ground query reads the top face and not a ray, 2026-11-29.** The
first fix for the leaning parapet threw away any hit that was not on the
box's own top, which is right and threw away too much: on a deck of turned
treads a ray dropped over the seam between two of them meets a side and
nothing else, and a long frame then found no deck under it and fell half a
metre through. Crossing the upright line with the plane the top face lies
in, and keeping the answer only where the crossing is on the face, answers
both. A face seen edge-on has no answer and is not a floor.

**A body that gets under a ramp cannot climb back onto it, 2026-11-29.**
`a_long_frame_does_not_drop_you_through_the_deck` runs at an eighteenth of
a second, which at the carried pace is a metre and a quarter a frame
against treads an eighth of a metre long. Round, the body ends up half a
metre under the deck at 0.511 along and stays there for the rest of the
run: it is blocked, so it covers eight millimetres in a frame, and the
ride allowance is `RIDES + RAMPS * away` measured on what you *covered*,
so covering nothing leaves a doorstep's worth and the deck 0.49 over your
head is out of reach. `over_a_step` will not take it either, being over
`STEP`. Measured rather than argued: `got 0.0087 wanted 1.2748 walls 31`,
every frame, unchanging.

Jake, asked which: *use what you asked for.* So the allowance reads the
distance you asked to cover, and being stopped no longer shortens your own
reach. What it costs is that a blocked body is set down on a rise it would
have walked onto had it got there, which is the same rise either way; what
changes is whether arriving is required first.

**It does not free this body, and that is worth saying.** Where it is
stuck the deck is 0.49 over its head and the carry is not running, so the
wish is 8.4 a second and the allowance 0.38. The trap the change removes
is real and this is not an instance of it. How the body gets under the
deck in the first place is still not found. Flat it never does, because
flat the frame's travel is a third as far.

**The lattice is laid on flat boxes, 2026-11-29.**
`room::tests::no_room_lets_you_in_and_not_out` walks a lattice over every
ground the building has and asks whether anywhere can be reached and not
left. It took the bridge, valhalla, the village and the field as upright
boxes while its grounds are flat, which out at the village is ninety five
metres apart: it found a body shut in at the village by boxes that are not
there. Each of those modules keeps a flat account beside its turned one
and this reads those, since what it is asking is a floor plan question.

The field's flat account is new. `field::solid` was the upright bounds of
the turned list, which is a leaning trunk's bounds and so four times the
trunk, and the doc over it already said it was for the tests that read
this field as a plan. The two accounts share `field::trunk`, which is the
one thing they agree about.

**Elysium's ring is measured against its own sky now, 2026-11-29.** It was
measured against the field's, which is the cheap way to be safe while
there is a ring out there to measure against. Round there is none, because
the curve is the horizon. This place is a box on its own layer and keeps
both its ring and its sky, so the question is asked of the dome it stands
in: the nearest point of the rim, which is the middle of an edge and not a
corner.

**And the tests, which are fifty and not nine.** The flag was flipped on
2026-11-29 to measure what it costs and put straight back. Fifty tests fail:
fifteen pictures, which are looked at and blessed on the day, and
thirty five that reason about a flat world. Twenty eight of those are in
`main`'s own, seven in `bridge`, five in `field`, four in `pond`, three in
`valhalla` and one each in `room`, `gate` and `elysium`. By the end of that
day the bridge's seven were one, the field's five were three, and `main`'s
twenty eight were twenty. They are not a
chore: each wants a judgement about what it was really asserting, since
some are about the bridge's profile and should test the profile rather than
the mapped mesh, and others walk and want round world positions.

The way through is to rewrite each so it is correct in both worlds, which
can be committed green while the flag is false, so the flip stays one line.

**The building's base, 2026-11-29.** Jake's own decision from the day
before, built: `base`. The building does not follow the curve and never
will, its floors being at nought and its cellar at minus three, so at its
own edge the ground has fallen away by its distance squared over twice the
radius, which at the far corner of the footprint is two metres. That left
a two metre lip round the whole building with nothing under it, which a
body walked under from the field and came up inside.

**It is the rock, and its parts are courses, 2026-11-29.** Jake: *it's
important to be specific because to me the rainbow bridge has a similar
concept at its base.* I had been calling this the apron, and the word
was already taken: `bridge::BANK_APRON` is the gravel skirt that spreads
past Bifröst's deck, and spec 0117's ballast is the heap it springs
from. Two things at two feet with one word between them is the fault
this building keeps making with numbers, made with a name instead.
Nothing here is an apron now. This is the rock, what it is cut into are
courses, and the bridge's own are its ballast and its bank.

**Steps and not a cliff.** A wall would stop the body and would also
shut the field off from the garden's own way out, which spec 0040 is built
on. So the rock falls in ten courses over eight metres, each a quarter of
a metre and so under `walk::STEP`, at a gradient `walk` carries you up. It
is square, like the building it carries, and hollow, because under the
footprint is the building and a slab there is rock where the wine is.

**Drawn in the stone the bridge is founded on**, since Jake asked for a
base like the rainbow bridge's and a second gravel is a second account of
what gravel is. Only two faces of each course are cut: the tread and the
face it drops over. The other four are buried, the inner one inside the
course above it, the ends in their neighbours round the corner and the
bottom three metres down, and two faces of two boxes in one plane is the
fault this building has made more times than any other. The picture is
laid in the world's own metres rather than nought to one over each face,
since a face here is forty metres long. — `base::tests::the_rock_is_walked_down_and_back_up`,
`base::tests::the_rock_reaches_the_ground`

**Except the top of its terrace, which is turf, 2026-12-04.** Where the
pad reaches past the building's own floors, west of the garden's west
wall, the rock lays a floor for itself. The plan out there is the cellar
and the baths, four metres down, and with nothing at the pad's level a
body let loose a metre west of the way out fell through it to the
cellar's roof and wandered under the garden. —
`field::tests::a_body_let_loose_outdoors_stays_in_the_world`

That floor is not an edge seen from the field, it is the ground the whole
west side stands on, so cut in the bridge's stone with the rest of the
rock it laid a grey floor over the garden's grass, its reeds and its lily
pads in every outdoor picture of that side. Jake: *turf on the level,
stone on the steps.* It wears the field's own turf at the field's own
tile, which is two meshes and not one, because a draw carries one
picture. The steps keep the stone, and they are where the rock reads as a
rock.

**And nothing at all while the flag is false**, since flat there is no gap:
the field's ground is two centimetres under the pad everywhere and the
rock would be a flush face in the plane of it, which is the one thing this
building has learned not to build. `the_clip_walks_the_whole_route` said
so at once.

**The footprint it skirts is `plan::footprint` cut off at the garden's
west wall**, and that cut is a judgement. The plan's own footprint is the
union of the lids and two storeys' cuts, which is right for a drawing and
reaches sixteen metres past the garden's wall: skirted eight metres
further out it buries Bifröst's foot at -36.85 and the climb starts inside
rock. The field begins at the garden's west wall, so that is where the
rock stops. What the building's outdoor edge really is has not been
written down anywhere, and until it is, this is one more place that
answers it.

**The footprint takes in the garden's ground, 2026-11-29.** Jake: *the
footprint should be the garden's ground too.* The plan's own footprint is
cut at waist height, so a floor with no wall standing on it is not in it:
the garden's ground runs to z 23.1 where the plan stops at 11.3.

**Which made the rock fall further than the ground does.** It fell the
same depth all the way round, measured at the rock's furthest corner,
and that is only tolerable while the footprint is small. Taken out to the
garden's own ground it overshot by nearly two metres at the way out, so a
body walking down the courses went below the field and into a trench with
the grass over its head. The ground falls by distance squared over twice
the radius and the distance round a rectangle is not one number, so the
course is cut into pieces along its own length now, each falling from the
pad at its inner edge to the ground at its
outer. — `base::tests::the_rock_reaches_the_ground`

**The rock is not the building, as far as `underfoot` is concerned.** That
asks whether anything of the building is over your head or under your
feet, in the flat frame the building is written in, and the rock's own
boxes are in the world's: its innermost course tops out at nought where
the ground twenty six metres away is a metre below that. Handed both in
one list, a body standing on the rock read as a body inside the building,
so the field's ground was never offered to it and it fell through the
moment it left the rock's edge. The rock goes into the walk's list after
the question is asked rather than before.

**And where the last field walk is now.** A body wandering out of the
garden comes to rest at flat -0.49 at x -19.40, z 17.28, which is world
-1.545 and is *inside* the rock's innermost course: that piece runs from
-2.09 up to nought. It sits there for a second and then falls. So it is
getting into the rock rather than past it, which is a different fault from
the one it had this morning and the next thing to measure.

**And it turned up a test placing a start inside the building.**
`field::tests::walked` placed every start on the sphere, including the
ones in the garden, which puts the body eighty three centimetres under the
garden's own floor at the way out. What had been catching it was the rock,
until the rock's footprint grew to take the garden in and the strip it had
been standing on became the inside of the frame. A flat spot in the
building is already a world spot, so only an outdoor start is placed, and
`field::open` is the one number that says which.

**The thing behind it is bigger than the base.** `room.solid()` holds a
flat slab a hundred and fifty nine metres by a hundred and sixty two at
ground level, which is the space beyond the door. Its far corner is two
hundred and thirty metres from the middle of the world, where the ground
has fallen eighty three metres. A skirt round that would be an eighty
three metre cliff. What that ground wants is not a base: it is the same
question the field answered by following the curve, asked of a region that
was built level.

**So it follows the curve, 2026-11-29.** Jake, told what it was: *the
space beyond the door should follow the curve.* That room is a hundred and
fifty nine metres square with a ceiling of 3.2 and four hundred and
forty one columns, and its far corner is two hundred and twenty nine
metres from the middle of the world, where the ground has fallen eighty
two. Followed round, the vault becomes a descent and its far wall stands
well below the door you came in by.

**The floor and the lid follow you and the rest is cut.** A hundred and
fifty nine metres of floor placed as one box is a tangent plane eighty two
metres clear of the ground at its far corner; cut fine enough to follow
it, it is a thousand boxes the walk sweeps every frame. What the field
does instead is carry a patch with you, and nothing outside a couple of
metres of your feet is ever asked. The walls and the columns are cut into
six metre pieces and laid, since those you meet where they are rather than
where you are.

**Swapped rather than added.** `behind::solid` is untouched and is still
what every question about the building's own plan reads: taking it out of
`Room::solid` broke ten tests that are about where that room is drawn, not
about what stops you in it. The walk asks for `Room::without_the_far_room`
and the laid reading instead, which is also what keeps this off the frame:
the first go filtered the flat boxes out of the walk's list by comparing
every box against four hundred and fifty, every frame.

**And its drawing, the same day.** A kept run's boxes carry a turn now,
which is one field on `standing::Run` and one rotation on the instance it
becomes. Everything else in the building is square and says so by carrying
no turn at all.

**The floor and the lid left the runs for a sheet.** A kept run is built
once and kept, so the drawn floor cannot be the patch that follows you;
and a hundred and fifty nine metres of floor laid on a curve is a surface
rather than a box. `behind::floor_mesh` cuts it at thirty two cells
across, which puts a cell at five metres and its middle under a centimetre
off the ground it follows. Flat it is the same sheet, so there is one
account of that floor either way rather than a box and a mesh that have to
agree, and `standing::Made::Ground` has nothing made of it any more.

**What the cut costs the drawing's own tests.** A drawn piece of that room
is no longer a whole collider box, so `the_shells_are_the_colliders` asks
it of `behind::solid_turned` instead, which is the same list the walk is
handed. And `a_run_is_one_room` asks which room a piece is in flat, since
a piece of the west wall fifty metres back stands five metres under the
world's nought.

**The field's wall was left square and should not have been, 2026-11-29.**
Its comment said it stands at the garden's edge a few metres from the
middle of the world. It does not: it is built round wherever you are and
runs the length of the field, so two hundred metres along it the ground
has fallen fifty five metres and a square wall is fifty five metres over
your head. A body walked east under it and out of the field.

What it holds up is three of the field's walks, 2026-11-29. The field's
other two were test faults and are fixed; these three are not. A body out
at the garden's west face stands up to two metres below the building's
flat pad, which is below the cellar's own ceiling, so walking east it goes
under the building rather than into it:
`you_cannot_walk_out_of_the_field`, which spec 0274 took
walks a hundred metres through where the wall is, and
`a_body_let_loose_outdoors` ends four metres under. No rewriting of those
tests answers it, because what they assert is true and the building is
what is wrong.

**The drawn ground was half the world, 2026-11-29.** Jake, looking at
the first daylight picture of the west side: *fix the ground drawing.*
`blitzkit::mesh::MeshData::sphere` is a unit ball and a unit ball is a
diameter, which its own `the_sphere_is_round` says in as many words: its
vertices are half a metre out. The ground was scaled by the radius, so
the ball that was drawn was 159 metres across where the one the walk
holds you on is 318. A body standing on the ground stood a hundred and
fifty nine metres over the thing being drawn, and what showed was the
rings of it edge on: stripes of grass with the sky between them, and the
trees and the litter hanging in the gaps.

`world::ground_mesh` builds the ball at its own size now, so there is
nothing left to scale and no second place the radius is
written. — `world::tests::the_drawn_ground_is_the_ground_you_walk_on`

**And the grass was cut at the waist's size everywhere, 2026-11-29.**
Found while looking for the stripes and worth fixing on its own. A
ball's `u` runs nought to one round every ring, and a ring near a pole
is shorter than one at the waist, so one count of tiles for all of them
lays the grass right at the waist and squeezes it everywhere else. The
building stands at a pole: fifty metres out the ring is 314 metres round
and was carrying a thousand tiles, one every 31 centimetres where the
grass is cut for two metres. Each ring carries its own count now,
rounded so the seam still
meets. — `world::tests::the_grass_is_cut_to_the_same_size_everywhere`

**And the rock was drawn as ten walls, 2026-11-29.** The other half of
what Jake was looking at. A course reaches `DEEP` under the ground it
meets so that it has something to stand in, and its outward face was
drawn to the foot of the box. What shows of a course is the step down to
the one outside it, which is its own share of the fall and is about a
tenth of a metre, so each of the ten hung a two metre wall below a step
of a tenth, and the rock read from the field as ten concentric walls
lying across the grass. The face stops at the course outside it
now. — `base::tests::nothing_drawn_of_the_rock_hangs_below_the_ground`

**The field's own questions are asked flat, 2026-11-29.**
`field::solid_turned` takes the world position the game walks in and
handed it straight to `wall` and to `cells_round`, both of which are
written in the building's own coordinates. The two part company as you
go out: four hundred metres north of the door the world's `z` is 310
where the flat one is 568, and the wall's span is counted off a ground
slab 160 metres each way, so the wall stopped a hundred metres short of
a body standing at the flat one. It walked east through where the wall
is and out of the field. Flattened once at the top and the patch left as
the one world question in
there. — `tests::walking_east_out_of_the_field_stays_on_the_ground`

**And the map is a map near the middle.** Found by the same walk, and
worth writing down because it is a property of the map rather than a
fault in anything. `placed` keeps distance from the middle, so across
itself it squeezes by `sin(turn) / turn`: six per cent at two hundred
metres out, twenty four at four hundred, and nine tenths at nine
hundred. A box written flat and placed carries its flat size into the
world, so out there it is wider than its own plan says, and a flat
distance is not a distance. That walk asks whether a body arrived at
the wall in world metres now, because read in flat ones a body resting
against the wall nine hundred metres out is seven and a half metres
short of it. Nothing in the building stands out that far: the field
reaches 160 and the horizon is 31.

A box's *height* over the ground is the other half of the same sum and
is fixed, in `world::laid` above.

**A step is measured from what you are standing on, 2026-11-29.** The
lift in `walk::over_a_step` sets you down a finger's width over the step
rather than flush on it, on purpose: resting flush counts as touching,
and the sweep after it then refuses the sideways movement and judges the
step to have gained nothing. What nobody had noticed is that a body part
way up a stair carries that clearance with it, and read off its own feet
the next riser is 0.08 shorter than it is.

Climbing Bifröst the clearance is there nearly every frame, because
every tread is a step. The kerb stands 0.52 over the deck against a step
of 0.42, so what is between them is ten centimetres and eight of those
were float. Flat, steering hard at the kerb the body floats 0.084 and
the kerb holds by sixteen millimetres; round it floats 0.108 and the
body climbs onto the kerb, walks along the top of it and off the side,
which is Jake's own recording from
2026-11-02. — `tests::the_kerb_keeps_you_on_the_bridge`

The probe now reaches a step above the surface under the body rather
than above the body. Standing on the ground the two are the same number
and nothing changes, which is why the whole flat suite is untouched.

**A box laid on the ground is sized at its own height, 2026-11-29.**
Flat `x` and `z` are distances walked *along the ground*, so two boxes
that touch on the plan do not touch once they are stood up above it:
`placed` pushes their middles apart by their own height over the radius,
which twenty two metres up is seven per cent. Bifröst's deck is a row of
treads 0.12 long laid end to end, and placed at their own middles they
came out 0.128 apart with eight millimetres of air between each pair.

The drawn deck never had the gap, because it is placed by its own
corners and so is genuinely longer at the top than at the bottom.
`world::laid` is the same answer for a box: the horizontal half widths
grow by that ratio and the upright one does not, since height over the
ground is height over the ground wherever you stand.

What the gaps cost, at an eighteenth of a second: walking a metre and a
half a frame, a body landed in one two thirds of the way up, where the
ground query looked straight down and found nothing between a step below
its feet and a metre above them. It stopped there with the deck half a
metre over its head and stayed for ten
frames. — `bridge::tests::the_deck_has_no_gaps_between_its_treads`

**Placing the wall was half the answer; a chord is not an arc,
2026-11-29.** Laid on the ground at its own middle and turned there, the
wall is right at its middle and nowhere else. The north stretch is a
hundred and sixty four metres long and its middle lands a hundred and
five metres out, where the ground is sixteen metres down. Seventy six
metres back along it, which is where the garden's north corner is, the
foot of that chord stands at 6.79 while a body on the rock there stands
at -1.24: eight metres of clear air under a wall meant to be a wall. The
body walked under it, east across the whole width of the building on the
rock's north courses, and stopped at the glass room's east face at x -3.00.

So the wall is cut the way the ground is, to `PATCH` about where you
stand, and placed at the middle of that cut. `field::walling` is the one
account of it, flat and round. At six metres from the middle a tangent is
six centimetres off, which under four metres of wall is a slot nothing
fits through. Spec 0274 took that walk and what holds the claim now is
  the one below it. — `tests::walking_east_out_of_the_field_stays_on_the_ground`

**And one of the two that were called game faults was a test fault after
all, 2026-11-29.** The note above says no rewriting of those tests
answers it. That was wrong about the start, not about the wall. The
rock falls from the building's pad to the ground over eight metres, so
for those eight metres it stands proud of the ground it is standing in
for: a metre west of the way out the ground is 0.98 down and the rock's
top is 0.10. Three of that walk's eight starts were in that band, and
`tests::walked` put each of them on the ground, which is inside the rock,
where nothing holds a body up. It stands them on the rock now where the
rock is what is there. `tests::stood` is that, and the rock is built once
for a walk rather than once a frame, which took the file from a hundred
and forty seconds to
one. — `field::tests::a_body_let_loose_outdoors_stays_in_the_world`

**The hole that test reported was not the base, 2026-11-29.** It was two
faults of frame in the test itself. It sampled every spot on the sphere,
including the spots the building holds up, which stand on a floor at
nought and do not follow the curve: a spot under the building's own
footprint is up to two metres below its floor and a ray down from it finds
nothing, which was five and a half thousand of the holes. And it asked
`underfoot` with a world position, whose flattening moves a spot by microns,
which is enough to put it the other side of a box face: the glass room's
east face is x -3.00 and the sweep runs on half metre lines, so one whole
column of fifty two answered one way flat and the other way round. `underfoot`
and `in_view` have flat faces now, for callers that have the flat spot in
hand, and the sweep asks in whichever frame the spot is in. It passes
round.

**`field::underfoot` asks in the flat frame now**, which that hunt turned up
first. Every question in it is about the building, which stands at the
middle of the world where the ground is flat and always will be, and read
as absolute heights its guard said anyone sixty metres out was in the
cellar.

**What the flag does not excuse.** A site is moved onto `placed` when it is
moved, and the day the flag flips is the day every site has to be right.
Anything still placing itself flat will hang in the air exactly as the
village does in the picture that started this.

**The walk takes turned boxes now, 2026-11-29.** `walk_turned` is the one
implementation and `walk` is its square face, converting through
`walk::upright`, which is the seam and is meant to be seen: everything below
that line works in turned boxes and every room above it still names its
own in `Aabb`. The day a room hands over a turned box it calls the other
face and the conversion goes with it.

What that cost, and it is worth writing down: the ground query cannot read
`max.y` off a turned box, so it drops a ray per box from over that box's own
upright bounds. Started instead from the top of the range it was searching,
every box standing above that range answered no distance at all, which is
what a ray inside a box honestly means, and read as ground at exactly the
range's top. Five rooms' walk tests said so at once.

**The frame is built, 2026-11-29.** `world::walked` is what the game calls
now. The scene is turned into the frame the ground puts under your feet,
walked at the origin of it by `walk_turned`, and the answer turned back. A
box comes back a box exactly, because an `Obb` carries a turn of its own and
the frame composes with it, so nothing is fitted and no wall grows by its own
diagonal. `aloft::walked_in_frame` is the same move for spec 0047's room,
which could only do right angles for want of that.

Flat goes straight through rather than through a frame that happens to be the
identity, and that is not an optimisation. The frame re-centres on you, so it
moves the origin whatever the turn is, and the property above says a walk is
not exact under a move. Skipping it is what lets this be committed with the
building still flat.

What it is worth, measured against the same walk without it: two seconds
that should cover 8.4 metres covers 5.8 at the middle of the world, 8.0 at
twenty five metres out, 3.7 at a hundred, and nothing at all at two hundred,
where level ground leans thirty six degrees in the world's own terms and is a
wall you walk into. Not a slide, and not monotonic, which is why the control
was run rather than reasoned
about. — `world::tests::you_stay_on_level_ground_however_far_out_you_are`

**And the ground has to follow you for any of it to read.** Written with one
patch held still, that test said the frame was losing eight per cent of a
walk. It was not. A flat patch departs from the sphere by its half width
squared over twice the radius, so eight metres along a twenty four metre
patch it stands eleven centimetres proud of the ground, and in the frame
that is a rise to be climbed. The field's patch is tangent where you are
because it is rebuilt under you, which is what `PATCH` being twelve is for.

**The sky and the horizon.** The field draws to 420 metres and calls that
*past the sky's own corner, which is the furthest thing there is.* Every
walkable radius in the table puts the horizon well inside that, so the blue
hills and the dome's corner go below the curve. What replaces them is open:
a world that curves away does not need a painted distance in the way a flat
one does.

**Another way in.** Jake asked for it in the same breath: coming back round
the far side, you arrive at the building's other face, and there is no door
there.

## What the sky's bodies set against, 2026-11-30

Jake, flying over the village: both the sun and the moon disappear above the
horizon as they move.

Both bodies fade out as they go under the horizon, and both were written when
the horizon was `y` nought. On a ball it is neither of those words. It dips
with how high you stand, 5.7 degrees from eye height and 27.3 from the forty
metres the fly-through looks down from, and which way is up turns with where
you stand, 14.4 degrees at eighty metres out, so the sky on the far side of
you reaches twenty degrees below level.

The sun went out at a height of `-0.15`, which is 8.6 degrees down. Flying at
forty metres that left it dying eighteen degrees above the ground, in open
sky, with the whole curve of the world still under it. On foot eighty metres
west of the middle, looking further west, it left eleven.

`world::over_the_horizon` is the one answer: a direction's height over the
horizon the eye actually has, as a sine. On a flat world it is the
direction's own `y` and nothing else, so nothing in the flat building moved
by a texel. On the ball it is the body's angle over local level plus the dip,
summed as angles and not as sines, because twenty-seven degrees is not a
small angle.

`moon::showing`, `moon::lit`, `sky::sun_showing` and `sky::sunlit_disc`
all take the eye now, the way `moon::off` already did. Where a body hangs was
always a question about where you stand, per spec 0099; how much of it there
is to see turns out to be the same question.

**And the moon had a second fade in the sun's terms.** Jake, after the first
half of this landed: the sun goes beneath the horizon but the moon just
disappears. `moon::DAWNS_AT` and `DAWNS_BY` put the moon's light out as the
sun climbed, which is what a full moon does at dawn, and flying at forty
metres that left it fourteen degrees over the land with a whole descent still
to make.

Those were never two numbers. `moon::at` hangs the moon opposite the sun, so
`sky::sun_up` is the moon's own height times the lean's length and
negated, exactly, every hour of every day. The dawn fade was a fade on the
moon's height all along, wearing the sun's clothes, and the clothes are what
tied it to a horizon at `y` nought. Put back in the moon's own terms it is
`0.0473` and `-0.2367`, the old pair run through that conversion, and the
flat sky does not know the difference: every picture with a moon in it came
back byte for byte.

So the moon has two fades on one number now, the land and the sky, and both
read `over_the_horizon`. They are near enough to look like one ramp and they
are not quite, so both stay.

## The hour belongs to where you stand, 2026-11-30

Jake, with the disc up over a black field: towards the end when the sun moves
past the planet, the globe doesn't light up in sync.

Moving the bodies onto the eye's horizon left everything else on the middle
of the world's. `sky::sun_up` is the plain sine of the clock, which on a
flat earth is the sun over everywhere, and on a ball it is the sun over one
spot. From a stand out on the lean, or from the air, that is a sun you can
see over a world that is still in the dark.

**Two readings, because there are two questions.**

`sky::sun_up_at` is the sun over the ground where you stand. It reads
`world::up_at`, so it turns with your longitude and not with your height.
This is what lights the world: `sunlit`, `filled`, `firelight`,
`lanterns_lit`, `gives_off` and the runestone's `nightly` all take it, and
through `filled` so does every colour in the building that is its own light.

**The dip counts, which took two goes.** The first answer had `sun_up_at`
read only the turn of the ground and gave the dip to `skylit` alone, on the
reasoning that the field below a flyer is genuinely still in its own night.
True, and what it draws is a sun in a blue sky over a black world, which is
the fault by its own name. Worse, `gives_off` divides the sun's and the
moon's discs by a fill the sky no longer agreed with, so both came out as
featureless white blobs: Jake, 2026-12-01, *there are lights traversing the
globe and they don't make sense*. They were the sun and the moon.

What the dip costs is the far side. From four hundred metres up, ground a
kilometre away is lit by your hour rather than its own. The normals hold the
worst of it, a surface facing away from the sun taking none of it whatever
the hour says, so what is wrong out there is the fill and not the light.

**Both are `sun_up` when the world is flat**, by an early return rather than
by arithmetic that happens to agree, so every threshold written against
`sun_up` means what it meant and all 1244 flat tests pass untouched, pictures
and all.

**What stays the world's.** The sun's *direction* is one direction for the
whole ball, and the scene casts one set of shadows from it. The far side of
the world is drawn dark because its ground faces away, which the normals do
on their own; what it does not get is a night-time ambient of its own while
you stand in the day. One scene has one fill.

**And the numbers stayed.** `SETS_AT`, `SETS_OVER` and their sun's pair are
untouched. They said what they meant all along; the line they were measured
from had moved.

## The picture stopped stretching, 2026-11-30

Jake, from the air under an overcast: the clouds seem to rotate around an
axis.

The sky's picture goes on as a disc seen from below, and the radius a
direction lands at was the angle itself. That stretches. A ring of sky a
degree wide at `down` from straight up is `sin(down)` of a circle round,
where a ring of picture at `out` is `out` round, so the two scales only
agree in the middle. Worse, the radius was read off the dome's own
parameter rather than off the angle, and the dome is twelve tall and eight
wide, which bends it again. Measured:

| looking | spent evenly | off the parameter, as it was |
| --- | --- | --- |
| 80 degrees up | 1.00 | 1.03 |
| level | 1.57 | 2.36 |
| 30 degrees under | 2.42 | 2.83 |
| the limb from 400 m | 6.13 | 4.73 |

Everything low in the sky was drawn two to five times taller than it was
wide, combed along a line out of the apex. That is the fan. The drift
slides the picture under the disc, and a fan with something sliding through
it reads as a turn about an axis.

**It was always like this and the flat world hid it.** `SKIRT` went to one
this morning so the sky carries on under the horizon, and a round world
gives you a limb to look past. Before that the sky stopped at your feet and
the bad half was never drawn.

**`SPREADS * tan(down / 2)` has no stretch in it at all**, being the
stereographic projection. Its price is that the radius grows as
`sec(down / 2)` squared, so how far down it can be told the truth is set by
how much radius there is.

**And the first answer put that too close in.** Told only as far as thirty
degrees under level, the run from there to the edge was seven to fifteen
times stretched, which is worse than what it replaced, and it showed the
moment anybody flew: Jake, from two hundred metres, *the clouds have some
serious defects*. The band that is badly mapped is exactly the band between
your horizon and the world's edge, and the higher you fly the more of the
screen it is.

So `TRUE_TO` is the limb from four hundred metres, 154 degrees down, which
is as high as anybody goes. Past it is behind the world's own edge. The
told part spends 0.498 of the half a radius the picture has, so there is no
room to go further, and `SPREADS` is what that leaves: 0.1149.

**What it costs is the scale.** An eighth of the radius overhead where
spending it evenly gives a sixth, so the same lattice draws a cloud about
twice the width it drew before. The octave sides are doubled to take half
of that back and `SKY` is doubled under them to keep the texels per cell at
the 2.7 they have always been. Measured, twice each, drawing the same
frame:

| | before | after |
| --- | --- | --- |
| peak resident | 2.916 GB | 3.07 GB |
| the whole run | 5.2 s | 5.4 s |

150 MB, which is more than the 67 the texture itself is: the picture is
built in a `Vec` before it is uploaded and the peak catches both.

**Clouds overhead are about twice the size they were**, and that is the one
thing here somebody might want traded back. The lever is the octave sides.

**And the four corners are baked after all.** They looked like a fifth of
the picture nobody could sample, `disc_at` never passing a half. They are:
the weather goes over by sliding the disc across the picture, so within a
minute the disc is nowhere near the middle and its edge is out in them.
Left out, that was a black wedge the size of the sky.

**And the sky's own gradient was reading the radius too.** `sky_wash`
deepens the blue from the horizon to the apex off how far out the picture a
pixel sits, which was the same question as how far up the sky while the
radius was spent evenly. It is not now: level is under a quarter of the way
out, so the whole deepening was crowded into the lowest band and the sky
above it was one flat blue. It reads `down_at` as well.

**Fifteen references moved**, which is every picture with sky in it,
`sky-clear` included: a clear sky has no cloud to comb but it has that
gradient.

## The flag stopped being a line, 2026-11-30

`world::ROUND` was a `bool` edited by hand. Running the suite the other way
was a source change, walking the world being built was a source change, and
the day one of those is forgotten every tool in the repository quietly
builds the other world. Which is what happened: Jake, the first time
`scripts/stand` ran out of a clean checkout, got the flat ground under a
pose he had taken on the ball.

**`world::round()`, and the ball unless something says otherwise.** The game
takes `--flat`, which is the whole of the choice. The suite is flat by
default, because seventeen of its pictures were drawn on that world and have
not been retaken, and `ROUND=1 cargo test` runs the other one. That is the
`sed` gone.

**It is read once and kept**, in a `OnceLock`, so what sits in the middle of
every placement is a relaxed load of a settled bool. Whether that is free is
a question to time rather than argue: a 300 frame film of the village on the
ball, three runs each interleaved, came to 11.11 s against 11.14 s for a
`round()` that returns a constant. The difference is inside the noise and
points the wrong way.

Both go away together on the day the last site is moved.

## A light out in the field, 2026-12-01

Jake, three times, and I looked for it three times in the wrong place:
*there are a couple lights on the surface of the globe*, and then, with a
picture and an arrow, *see, just above the pond, it moves up*.

It is the sun's own highlight. The field's ground is pushed with
`aim::VOID`, under a comment saying no highlight at all, and `VOID` is not
that: it is the tightest highlight in the building, a few thousandths of a
degree, meant for the floor of the room behind the wall. `aim::NO_SHINE` is
nought, which the engine reads as none, and it already carries Jake's own
note from 2026-11-09 about the figure's skin: *a tight spot is still a
bright spot*, and a small one at full strength sliding over anything curved
is a bead of plastic.

Flat, the ground is a plane and nobody ever found the spot. Round, it is a
ball, and a ball with a sharp highlight has exactly one: a bright point out
on the grass that slides as the sun or your eye moves and reads as a light
somebody left out there.

**What found it, after three wrong answers.** It vanishes at night, so it
is the sun's. Moving the camera twelve metres sideways moved it thirty-three
pixels down the screen and none across, where a fixed object at that range
would have moved eighty-seven across, so it is not an object. And two views
thirty metres apart triangulate it to eighty metres under the ground, which
is where a reflection lives and where nothing is.

The pond's own lip goes with it. It is drawn in the ground's texture and
the ground's colour so that the join cannot be seen, and a surface that
takes a glint beside one that does not is a seam.

**And the ground was not the only one.** Jake, with the ground's own fixed:
the specular highlights running the globe are still there. Nine more things
out in the field asked for `VOID`, three of them under comments that say in
so many words that they want no highlight: the rainbow (*a hot spot sliding
along an arc is a wet plastic tube*), the sprigs (*a wet green streak across
a thing that has no surface*), and the needles. The rest are the pond's
bank, bed, isle and verge, the leaf litter, the tufts and the flowers. None
of them is a polished surface and every one of them is scattered over the
field in its hundreds, so what they make between them is not one light but a
field of them, lighting and going out as you walk.

All ten read `NO_SHINE` now, and `VOID`'s own doc says what it is not, since
the comment saying "no highlight" beside a constant that gives one is how
this happened ten times over.

Nothing flat moved: 1247 passed with no reference re-blessed, which is what
you would expect of spots nobody could find.

## Three things at Valhalla were not on the ball, 2026-12-15

Jake, off a clip taken over the stores: *roofs are still broken, people
still walk through walls and objects, and i'm still at a tilt.* Three
faults, one family. Everything at the steading is carried rigidly from the
bridge's top, and each of these was something that had opted out of that
without anybody noticing, because near the middle of the building every
frame agrees with every other and the fault is nought.

The steading is eleven hundred metres round the ball, which is 20.46
degrees, and six hundred up, which stretches a placed arc by a fifth.
That is where the three of them came from.

**The roof pitches.** `Transform::with_rotation` sets a rotation rather
than turning what is there, so a lean applied to `rides_on_top`'s answer
threw the ground's turn away. Written up in spec 0296.

**The people.** `stand` worked out its own frame with `world::riding` at
the figure's own feet, which is right for everybody in the field and the
village, who stand on the ball where they are. The steading does not: it
is carried, and placing stretches an arc by the radius plus the height.
A figure written seventeen metres from the anchor was drawn 3.2 metres
further out than the wall beside it, and the one at the far store 6.4.
They were not walking through the walls so much as standing where the
walls were not.

**The tilt.** `turned` was the identity everywhere but a ride, on the
reasoning that a walker's frame is already in `placed`. The walking was
right and the looking was not. The ground is bent under you and the eye
stayed level with a flat world's Y, so standing on the steading's lane
and looking straight ahead put you face down at the floor with the
storehouse beside you rising off the top of the frame. It is your own up
now, wherever you stand, which at the middle of the building is plain Y
and the identity it always was.

**And the plate could not read its own line back.** `where_you_are` prints
the eye as a world `y` and `stand` inverted that with `pose.eye - EYE`,
which is the right inverse only while your up is the world's. The camera
stands at `at + over * d`, so the `y` it reports is `at.y + over.y * d`,
and at the steading `over.y` is 0.936 while `at.dot(over)` carries 808
metres of the way round the ball: a line pasted back put the eye 417
metres under the floor. Nothing caught it in play, because `update` eases
the eye to the feet and `EYE_TRAILS` clamps it there on the first frame.
The game walked it back before anybody could see it and the plate was
wrong on its own. The format is unchanged, so a pose written down last
week still means what it meant.

**And three tests had each written the eye out by hand** as a world `y`,
which is the same mistake in the same places: the plate's own round trip,
the room behind the wall, and the cloud deck. The last two fail loudly
once your up tilts, one of them with *this test is asking nothing*, which
is the assertion that was put there for exactly this and is the only
reason the cloud one did not pass while measuring air.

The third one is the one worth remembering. It was written down as a
fact about the building, it was true when it was written, and it stayed
true for as long as nothing stood far enough out to measure it.

## Two more of the same family, 2026-12-16

Both are a point at Valhalla read through the wrong one of the three maps
up there, and both were invisible at the arcade because down here the maps
agree.

**The hall's own camera.** `carries_pose` carries a pose rigidly from the
bridge's top, which is the landing's frame; the hall is placed in its own,
anchored at its middle and bedded by `set_into`. The two anchors are twelve
metres apart on a ball eighty across, so the frames differ by nine degrees,
and the hall is twenty-four metres long. Measured: the camera for
`valhalla-hall` stood 0.585 over the boards and what it was aimed at stood
7.072 over them, which is why that picture had been filling with ceiling and
why nudging the pose by the bedding made it worse rather than better. A pose
`indoors` is carried by the hall now.

**And `--go`.** `landmark::posed` exists because four callers need it and
the note over it says so. There was a fifth: the flag read the landmark's
flat point and stood you on it, which at the arcade is where you wanted to
be and at Valhalla is six hundred metres over the field in the hall's
coordinates. Jake found it as `--go valhalla-hall` dropping him out of the
sky. The reading is one function now, `stands_in`, so something other than
the command line can ask it, and a test does.

## And the watchman was asking about the plan, 2026-12-16

The same family again, and the worst of them, because what it broke is the
way in. `gate::opened` measured from `gate::at`, which is where the gate
stands on the plan, to the body, which is placed: two hundred metres apart
by the time the deck is up, measured as the gate at x -1143.7 against a
body at x -1329.0 standing in front of it. So the watchman had stopped
letting anybody through and nothing said so, because his test handed the
plan's own point back as the body and asked whether the gate was near
itself.

It measures across the ground in the body's frame now, which up there is
the ball's. Jake found it by starting in the hall, walking out, and meeting
a shut gate two metres away: *if i start in valhalla the door should
already be open.* That is the other half, and it is a rule rather than a
patch, since the gate only ever swings open: a run put down past the
watchman has been let through, so it starts open. Put down anywhere else
it starts shut, which the nook is the control for.

## Acceptance criteria

**The module is `world` and not `globe`.** `globe` is the desk globe in the
nook, spec 0006, and it has a `RADIUS` of its own.

The map exists and these hold now:

- The building's own ground is where it always was, so moving to a curved
  world is not a rebuild of the arcade. — `world::tests::the_middle_of_the_world_is_where_the_building_stands`
- A flat position and the point it stands on say the same thing whichever
  way you ask. — `world::tests::placing_and_flattening_undo_each_other`
- A distance from the middle is the distance you walk, which is what lets
  the rooms go on meaning metres. — `world::tests::a_distance_from_the_middle_is_the_distance_you_walk`
- The drop under a footprint is the number this spec's table puts there. — `world::tests::the_drop_is_the_one_the_spec_puts_in_its_table`
- Up turns as you walk, which is what the bridge leans with. — `world::tests::up_turns_as_you_walk`
- Looking straight ahead is level with the ground under you, wherever on the
  ball you stand. — `tests::looking_straight_ahead_is_level_with_the_ground_under_you`
- The horizon is inside what the field draws, at every lap in the table. — `world::tests::the_horizon_is_inside_what_the_field_draws`
- How far the horizon dips is how high you stand, and the ground at the far
  end of what you can see reads as nought over
  it. — `world::tests::the_horizon_dips_with_how_high_you_stand`
- A body the flat sky has already put out is still in open sky on the ball,
  both from the air and from a stand out on the
  lean. — `world::tests::a_body_the_flat_sky_has_put_out_is_still_up_on_the_ball`
- The moon's dawn fade is the same two moments it always was, said as the
  moon's own height rather than the
  sun's. — `moon::tests::the_dawn_fade_is_where_it_always_was`
- The sun's own height and the hour are one number, so the hour can be asked
  from a place without moving anything written against
  it. — `garden::tests::the_sun_s_own_height_and_the_hour_are_one_number`
- A sun that is up for you lights the world you are looking at, from the
  air as much as from a stand out on the
  lean. — `garden::tests::a_sun_that_is_up_for_you_lights_what_you_see`
- A round cloud in the picture is a round cloud in the sky as far down as
  it is told, what it is told reaches past the world's own edge from four
  hundred metres up, and there is no room in the picture to tell it
  further. — `sky::tests::the_picture_has_no_stretch_in_it_where_it_is_told`
- Nothing in the module is a second radius, so the one number is cheap to
  change. — `world::tests::the_only_measurement_in_here_is_how_far_it_is_round`
- Walking does not depend on where the scene stands, which is what lets it
  run in a frame that follows you. — `walk::tests::walking_does_not_depend_on_where_the_scene_stands`
- A body is moved and stopped by boxes that can be turned, and a square world gives exactly what it gave. — `collision::tests::turning_the_world_turns_the_answer_and_nothing_else`
- While the world is flat, the map puts everything where it already was. — `world::tests::a_flat_world_puts_everything_where_it_already_was`
- And it walks exactly as it always did, where the frame it skips is a real
  turn. — `world::tests::a_flat_world_walks_exactly_as_it_always_did`
- A shape placed on the ground and read back is where it was, within a
  degree and two millimetres, which is what lets the tests that say what a
  thing is shaped like go on asking in flat
  terms. — `world::tests::placing_a_shape_and_reading_it_back_leaves_it_where_it_was`
- Ground that is level where you stand holds you up, however far round the
  world that is. — `world::tests::you_stay_on_level_ground_however_far_out_you_are`
- The sky covers every direction and not only the ones above level, and the
  dome and the picture laid on it read the same sky from either end. —
  `garden::tests::the_picture_and_the_dome_read_the_same_sky`

Nothing is mapped through it yet, so these name tests that do not exist:

- Walking one circumference in a straight line returns you to where you
  started, within a body's width. — `world::tests::a_straight_walk_comes_back`
- A structure's base levels its own footprint against the surface under it,
  with no step at its edge you can trip on. — `world::tests::a_base_meets_the_ground_it_stands_on`
- The bridge's deck follows the surface, so its landing is level in local
  terms at any radius. — `bridge::tests::the_landing_is_level_where_it_stands`
- The static world carries a turn and a room's boxes still stop you. — `world::tests::a_turned_room_still_holds_you`
- A pose indoors at Valhalla is carried in the hall's own frame, so it
  stands on the boards at both ends of the
  room. — `valhalla::tests::the_halls_pose_is_in_the_halls_own_frame`
- A landmark stands you where its own map says, whichever reads
  it. — `tests::a_landmark_stands_you_where_its_own_map_says`
- The watchman measures to a body where the body is, and the plan's own
  point is not a body. — `gate::tests::the_watchman_lets_you_through`

### Verified by hand

- The building sinks behind the curve as you walk away and rises again ahead
  of you on the way round. Run it and walk one lap.
- From high in fly mode it reads as a ball and not as a plane. Run it with
  `--fly` and go up.
- No seam anywhere. There is no edge to find, which is the point, so this is
  looking rather than measuring.

## Out of scope

**The other games.** This is the arcade's world. Nothing in `games/` has a
field, and the engine gains nothing here beyond the static world carrying a
turn, which is a change it wants on its own terms.

**Elysium.** Spec 0133's place is a box on its own layer and stays one. A
second world's shape is a second decision and bundling it here would be spec
0134's mistake run backwards.

**Everything that maps through it.** The first commit was the map and its
tests and nothing else, which is why `world` carried an `allow(dead_code)`
with a note saying when it comes off. Moving a room onto it waited on the
two changes above, and doing one of those in the same commit as the map
would have made both harder to read.

The allow came off on 2026-12-05 and the note was right about what it was
hiding: `turns_over` had never been called by anything, and is gone.
`around` is asked by two tests and by nothing else, so it is built for
them, behind a `cfg(test)`. Nothing in the module is excused from the
check now, which is the state the note was written to reach.

That move cost one thing on the way through.
`the_only_measurement_in_here_is_how_far_it_is_round` reads the module's
own source and cut it at the first `#[cfg(test)]`, and with `around`
wearing one up in the code the scan stopped at line 171 and called the
other six hundred and ninety clean. It cuts at the tests module now,
which is what its own comment said it was doing.

## A hundred and seventy two triangles the rock never drew, 2026-12-18

Found while asking what the steps in the meadow are for. `base::stand`
writes a face's four corners for a wall looking along positive x or
positive z, and the two sides looking the other way took the same order.
The renderer culls by winding and lights by normal, and those are set in
different places: every one of those faces carried the correct normal
and would have been lit correctly, and none of them was drawn. Of the
rock's 742 triangles, 172 were wound inward, which is every riser on the
south side and every riser on the west.

Nothing caught it because a riser is about a tenth of a metre tall, so
what showed through the hole was the grass that would have been behind
it.

The order is reversed now when the face looks the other way, and
`base::tests::every_face_is_wound_the_way_it_faces` reads all three of
the rock's meshes and compares each triangle's winding against the
normal its own vertices carry. It is the general form of the fault, so
it holds for the treads and the terrace too.

## Six things on the rock you walked straight through, 2026-12-18

`standing_on` asked `field::underfoot` of a list with the rock in it,
and then asked it again of a list without. Both lines were there: the
earlier one came in when the world went round, the later one with a note
saying it must come after and not before. The note was right about the
reading and wrong about which half of the field it was protecting.

`underfoot` is a question about the building: whether any of the plan is
over your head, around you, or under your feet. The rock's boxes cover
the whole pad and reach `base::DEEP` below it, so a list holding them
answers yes everywhere on the rock, and a body standing on the rock read
as a body inside the building. That is what the note describes.

What it took away was not only the field's ground. `field::solid_turned`
is the ground *and* everything standing in it, so a body on the rock
lost the trees and the bushes too: six things with height to them stand
inside the pad's own rectangle, mostly on the lawn over the baths, and a
body on the rock walked through all six.

Two questions, so two lists. `field::ground_turned` is the patch under
your feet and is still asked behind `underfoot`, because over the pad it
is not what holds you up: offered there, it settles a standing body by
two centimetres, which
`tests::a_walked_corner_turns_as_far_as_a_pivot_and_goes_somewhere`
reads as a pivot that walked. `field::things_turned` is the plank bridge
and the trunks, and goes in wherever you are standing.
`tests::what_grows_on_the_rock_is_still_in_the_way` asks the field what
grows on the pad rather than naming a spot, since what is out there is a
scatter, and fails if the walk cannot feel it.
