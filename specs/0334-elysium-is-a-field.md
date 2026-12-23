# 0334 Elysium is a field

**Status:** implemented
**Date:** 2026-12-21

## Goal

Make the place past the glass read as Elysium rather than as a beach.

## What Jake asked for

2026-12-21, standing on the sand: *elysium in general needs a lot of
attention, it's not clear that's what it is. it kind of just looks like
a beach.* Then: *i'm thinking taking inspiration from elysium in russel
crow's gladiator.*

## Why it reads as a beach

Because it is one. Spec 0133 built a near shore, a band of water, a far
shore and a ruined colonnade on it, under the same sky and the same
clock as the rest of the building. Sand, sea, a blue midday sky and some
ruins in the distance is a coast with ruins on it. Nothing in the frame
says anybody arrived anywhere.

The film's Elysium is four things and none of them is architecture:

- **Wheat to the waist**, filling the frame, which a hand goes through.
- **A low sun and warm air.** Everything in it is one colour.
- **A line of cypresses**, which is the only vertical in the shot.
- **A door standing open** at the end of a path, with nobody in it.

Ours has the fourth in a way, the colonnade being somewhere to walk to,
and has none of the other three.

## What changes

In three pieces, so there is a picture to look at after each.

**One: the light and the air.** Elysium gets its own hour and its own
haze rather than the building's. Sun on the horizon, long shadows, air
warm enough that the far side of the field is gold rather than grey.
This is most of the difference and none of the geometry.

**Two: the wheat.** The sand becomes a field you walk through, at the
height of your own hands, moving. The arcade already grows things in a
field this way, so the work is a crop rather than a technique.

**Three: the end of the path.** A line of cypresses and a low house with
its door open, past the ruins, and walking through the door puts you
back at the ball.

## The water and the ruins stay

Jake: *I like the ruins and the water, but i want to add the golden
field low sun cypresses, open door.*

Which is the better answer than taking them out, and the mythology
agrees with him rather than with the film. Homer puts the Elysian plain
at the ends of the earth beside the stream of Ocean: no snow there, no
storm, no rain, and Ocean forever sending up the shrill West Wind to
cool men. The water is Ocean. It is why there is a wind at all, and the
wind is what moves the wheat, so the two things he wants to keep are
what make the one he wants to add work.

## Where the open door leads

Back out.

Elysium is the one afterlife in the ancient world that is not final.
In Virgil, most souls spend their thousand years there, a summons calls
them to Lethe, the water takes their memory, and they go back up and
begin to want bodies again. Only a very few stay. So the door at the
end of the field is not a room and not a further prize: it is the way
out, and walking through it puts you back in the white room at the
ball.

That is worth more than it sounds. The ball is how you got in and has
been the only way back, so this place is a pocket you reverse out of.
A door at the far end makes it a passage. It also gives the field
somewhere to be walking to, which is the whole difference between a
field and a lawn.

**And not the Isles of the Blessed**, which was the other candidate:
Pindar sends those who kept their oath three times on either side
across Ocean to the tower of Kronos. That is a place you earn, and
spec 0133's whole argument is that this one is not earned and not
announced. A second prize at the end of it would undo that.

## What else the mythology is good for

- **Its own sun and its own stars**, which is Virgil, almost in those
  words: a wider air clothes those plains in purple light, and they
  know their own sun and their own stars. So the low gold is a fact
  about the place rather than a grade over it, and giving this layer
  its own clock is the accurate thing as well as the cheap one.
- **The West Wind, always.** One direction, off the water, never still
  and never a gale. Everything that moves here moves with it.
- **Rhadamanthus**, who is who Homer says lives there. Valhalla has a
  watchman; this has a judge who is not a gate, because nothing here is
  earned. Left for later rather than cut.

## What is not settled

- Whether the house at the end is a house or only a door in a wall.
- Where Lethe is, if the water is Ocean. They are not the same river
  and both cannot be the band you wade.

## One: the light and the air, 2026-12-21

Done. The hour went from 0.17 to 0.47 and nothing else moved.

Six hours rendered from the near shore looking across the water at the
colonnade, then two more facing the sun, because the first six were all
looking the wrong way: `sky::sun_up` is a sine with the sun crossing in
x, and the walk runs in z, so from the shore the sun is always off to
one side and none of the first six had any gold in them at all.

0.04 is a dawn and the light would come off the wrong side. 0.40 and
0.44 are still afternoons. 0.49 has nothing left to walk by. 0.47 puts
an orange band along the horizon under violet, warms the sand, and
takes the colonnade back into it. The same hour the bridge was given,
by the same method and separately.

**And no haze of its own**, which was the other half of this piece on
paper. `what_the_air_lends` takes the haze's colour from the sky at
the hour, so moving the hour moved the air with it: the far shore
recedes into the gold already and a second number here would be a
number to keep in step with the first.

**Sidelight, and it stays sidelight.** The sun crossing in x and the
walk running in z is not something an hour can fix, and it is the
better light anyway: shadows lie across the way you are going, and
when there is wheat here the heads will be lit from the side rather
than flattened from behind.

**The criteria stay in spec 0133**, which is where this place's are
and where they have to agree with each other. That spec's line about
the sun now says low and going down as well as up, and names the test
that holds it.

## Two: the wheat, 2026-12-21

Done. It stands 1.05 up, which is a hand's height: the shot this comes
from is a hand going through the heads of it, and chest high is a crop
you cannot see out of.

**The field's own answer to what a plant is.** `field::blades` draws a
tuft of grass as a silhouette on three crossed planes and lets the
engine's cutout throw the rest away, because grass is not a solid of
any shape. Neither is wheat. So `elysium::ears` is that picture with a
different outline, on `field::tuft_mesh` at a different scale: a blade
bends and narrows to a point, a stalk goes straight up and carries an
ear, and the outline is the whole of what reads from standing height.
The first ear was a spindle fattest in its own middle, which at this
size is a lump on a stick; it fattens off the stalk and tapers to a
point now.

Grown round the eye out of each cell's own numbers, like the field's
cover, so nothing is kept and walking away and back grows the same
crop.

### Three things it took to stop being mud

**The tint, which is 2.4 and not 0.6.** The sun here stands at 0.187 of
full and the rest of the light is the sky, which at this hour is
violet. A reflectance under one against that is a grey-mauve crop,
which is what the first build was: the colour was right and there was
no light on it. The crop reads gold because the number is past one,
and it only ever has to work at one hour, which is this place's whole
point.

**The ground under it, which is the crop's colour now and not sand.**
`wheat` is grown to `WHEAT_REACH` and the far shore is further off
than that, so from the near shore the stalks ended at a line with
sand running on to the colonnade. The field never has this because
grass goes on in every direction and you cannot see the line; here
there is forty metres of open water in the way and the line is on the
other side of it. `aim::ELYSIUM_FIELD` makes the ground what the crop
is, so past the reach it reads as the field going on. The wet strip at
the waterline stays sand.

**And a reach of a hundred metres, which costs.** At forty the far
shore was a fringe at the waterline, and that is the one view this
place is always looked at from. At a hundred and full thickness the
frame took 15.97 ms of its 16.7, all of it on the processor building
and pushing twenty thousand stands; the card drew them in three.

So the crop thins with distance: full to 18 metres, down to a tenth of
that by a hundred. Thinner and not smaller, because fewer stands grown
bigger is a crop that swells as you walk towards it, and invisible
because the ground is already the crop's colour. Continuously, because
in steps a cell gains forty stands at once thirty metres out, which is
a patch of ground growing a crop while you watch.

Measured at the two views that matter. Across the water from where the
stair lands, half the reach is sea: 4.9 ms. Standing in the middle of
the far shore with land the whole way round, which is the worst this
place has: 11.31 ms, 95th 12.22, worst 13.66. The first pass at those
numbers was 13.43 and a 25.81 worst, which is what moved the thinning
from a fifth to a tenth.

### What this does not do

The light is sidelight and the crop is gold facing the sun. Facing
away from it the frame is violet and the wheat is the only warm thing
in it, which is what an evening is and is not something an hour can
fix.

## Three: the end of the path, 2026-12-21

Done, and the place is a passage now rather than a pocket.

**The lane.** A door at the end of nothing is a door in a field, so
there is a way to it: bare ground from the waterline, through the
colonnade, to the house. Half a column off the crossing's own middle,
because the colonnade has fifteen columns centred on that middle and a
lane down it walks into the eighth. The walk from the water stopped
dead at the ruin on its first run, 36 metres short of the door.

**The cypresses.** Seven pairs, from the ruin up to the house, none of
them the same height or evenly spaced. What they are for is the
vertical: everything else here lies down. The water, the shore, the
crop, the colonnade's own fallen half. They are the only thing
standing up between the ruin and the door, and the door is at the end
of what they make.

Matte, which took a second look. Drawn with the building's pinpoint
highlight they each wore a lit stripe down their whole length: a
pinpoint on a shape this close to a cylinder is not a point.

One turned mesh, not a tree. A cypress has no outline a foliage system
is needed for: it is a spindle fattest a fifth of the way up, tapering
to a point, and nearly black. No bole either, since a Mediterranean
cypress carries foliage to a foot off the ground and the foot of this
one stands in metre-high wheat.

**The house.** Low, long, plain, with a tiled roof that oversails, and
a door standing open in the middle of its front. The one thing out
here that is not a ruin. The near wall is two jambs and a lintel
rather than a box with a hole in it, which is how every other opening
in this building is built and is what makes it read as a door.

**And the door is the way out.** Walking into it is the same gesture
as walking into the glass: one `Option<Vec3>` apiece, read by the same
two lines in the game loop, so the two ways out of this place cannot
drift apart. It puts you down beside the ball in the room you came in
by, facing the stair.

Beside it and facing the stair is the one placement that does not
undo itself. In front of the glass, still holding forward, you walk
straight back in; behind it you face the room's dead end. So this is
the one arrival in the building that turns you, against the rule the
glass keeps, and for a reason the glass does not have: there the two
rooms stand end for end, and here you walked north out of a door in a
field into a room that has no north.

### The ruin gives up one fallen column

A column falls along its row, east off its own foot, so it reaches
three and a half metres on and the one that blocks a lane is not the
one beside it. The back row's seventh stood four metres short of the
way up and lay straight across it.

It stands now, by the lane's own footprint rather than by a number
somebody wrote down, which is the rule this building already uses for
the village's carts, the bridge's abutment and the pond's stone. The
ruin's lists say which columns are down and this says which of those
cannot be, so the lane costs the colonnade one fallen column and
nothing else.

### Criteria

Spec 0133 holds this place's criteria, because that is where they have
to agree with each other, and the four this piece adds are there with
the rest:

- `elysium::tests::the_lane_is_walked_from_the_water_to_the_door`
- `elysium::tests::only_the_doorway_takes_you_home`
- `elysium::tests::a_crossing_leaves_you_clear_of_the_glass_and_facing_the_stair`
- `elysium::tests::the_cypresses_stand_off_the_lane`
- and `tests::the_door_at_the_end_of_the_lane_puts_you_back_at_the_ball`,
  which drives the game rather than asking it.

## Four: what it is like to look at, 2026-12-21

Jake, standing between two columns of the colonnade and looking up the
lane at what piece three had built: *the cypresses could be more
detailed and not so smooth, and the building with the door could be
more ornate or obvious in some way, i can barely tell it's there.*

Both are the same fault from the same cause, which is that each of them
was the cheapest shape that would do.

### The trees

A cypress was `cellar::turned` on a spindle profile. `turned` is a
lathe: it takes the width at a height, so the only roughness it can
carry is rings, and what it makes is round at every height and lit as
one smooth surface.

So the cypress has its own `MeshData::surface` instead, which reads the
way round as well as the way up. The profile under it is the same
spindle; what the roughness does is take the lathe off it, a fifth
either way, on three waves of different lengths. The waves round the
tree are whole numbers of turns, or `u` comes back to a different
radius than it left and there is a crease down one side.

Twenty-six faces round and sixty-four rings up, because at fourteen and
forty the faces were wider than the roughness and smoothed it back into
a cone. Three of them, for `field::kinds`' reason: two reads as two.

### The house

It was a box with a dark slot in it, two hundred metres off, behind
seven pairs of trees.

A porch, which is two posts, a beam and a slab, and the posts are the
colonnade's own column mesh at a tenth the scale. That is the point of
them as much as the shape is: the ruin is what this house would be if
nobody kept it, and the geometry can say so for one mesh that is
already loaded. Two steps up to the threshold, widening downwards the
way the colonnade's stylobate does.

And a light in the open door. Not a lamp, or not only one: a lamp
lights what is near it, and what had to carry two hundred metres is the
opening itself. A panel set back in the doorway, in a colour past one,
glows with nothing shining on it, which is how the cellar's neon works.
The lamp is there too, for the posts and the jambs when you are at it.

The house is half a metre taller and the roof steeper, so more tile
shows above the trees.

What this buys, which the brief asked for and piece three did not
deliver: from the near shore, across the water, the red roof and two
dark cypresses now read through the colonnade's middle bay. The
destination is visible from the arrival.

9.92 ms up the lane, 95th 10.71, worst 12.17.

### Criteria

- A cypress is out of round at its own height, and the three are three
  rather than one mesh built three times:
  `elysium::tests::a_cypress_is_rough_round_as_well_as_up`.
- No porch post stands in the doorway, and the light sits behind the
  opening rather than proud of it, in a colour past one:
  `elysium::tests::the_porch_frames_the_door_rather_than_filling_it`.
- The lane is still walked from the water to the door with the porch in
  the way: `elysium::tests::the_lane_is_walked_from_the_water_to_the_door`.

## Five: a hole in a wall is not a door, 2026-12-21

Jake, standing in front of the house piece four had built: *it doesn't
quite read like a door, just a flat panel in a wall. walking through the
water doesn't sound like water, it sounds like hard wood.*

### The door

It was an opening the wall's own thickness deep, with the lit panel
filling it edge to edge: a rectangle of one colour inside a rectangle of
another, which is a picture, at about the scale a picture is hung.

Three things make a door read, and it had none of them.

Depth, so the jamb's returns catch the light at an angle and the opening
is a hole rather than a patch. A surround standing clear of the wall,
which is the band the eye reads as a frame, with a threshold under it. A
leaf, standing open against the return, which is the only one of the
three that cannot be anything else. Spec 0334 asked for an open door and
got an opening.

And contrast, which is what the first three are for. The house's own
colour came down, the light in the door went up, and the leaf sits far
under both. A door drawn in one value is the flat panel he saw whatever
shape it is.

The leaf brought a fault of its own, and it is one this building has had
before. A leaf 1.6 wide swung two thirds of a right angle reaches 1.47
metres back, and the opening it swings into was 0.85 deep, so the door
stood through the wall behind it. The depth of a hole and the swing of a
door are two questions with near answers and not one question, so each
is written down where it belongs and the test reads one off the other.
Same shape as the imaginarium's way up.

### The water

`noise::underfoot` could not see a layer. It asks `room_at`, which
answers from x, y and z alone, and spec 0133 laid Elysium over the
building's own coordinates. So the shallows, which run over the stair's
footprint, were the stair: boards.

This is the fourth of the lists spec 0134 names, and the third to leak
the same way. The voices leaked, then the lamps, and now the floor.

Water where you are wading, by `elysium::wading`, which is the same
question the baths ask of their own pool. Grass everywhere else, and
that one is standing in rather than a decision: the crop is nearly all
the walkable ground out there and grass is honest about it, but the lane
and the strip at the waterline are sand and there is no sand recorded.
Gravel was the other candidate and is what the field borrowed until spec
0318, which Jake heard as a construction site.

### Criteria

- The leaf stands inside the opening it swings into, and the door is
  read by three values rather than one:
  `elysium::tests::the_leaf_stands_in_the_opening_and_is_dark_against_the_light`.
- Elysium is walked on its own ground, and the building under it still
  answers for itself:
  `noise::tests::elysium_is_walked_on_its_own_ground`.

## Six: is this what a roof looks like, 2026-12-21

Jake, standing off the house's west side: *is this what a roof looks
like in elysium?*

No. Two faults in that one picture, and the reason neither had been
caught is that every previous picture of this house was taken from the
front, straight down the lane.

The lean carried the wrong sign, so the slopes rose outward from a ridge
sitting at the wall head. That is a valley, and from the side it is a
wide V with the sky coming through it. From the front it is a pale band
above the wall either way.

And each end was open. A box with a pitched lid over it has a triangle
at each end that nothing fills, and nothing filled them.

The triangle is `valhalla::gable_mesh`, turned a quarter. It is the one
flat gable this building has, written for the hall's ends, and it lies
in its own plane: what stands it across the end of a house running the
other way is a turn, not a second mesh. A second one was written here
first and thrown away, which is the fault the cellar's stair foot and
the baths' doorway already exist to stop.

The test reads the slabs' own corners rather than the constants they
were built from, because the sign was in the constants' arithmetic and
not in the constants.

### Criteria

- The two slopes arrive at one ridge, that ridge is over both eaves and
  at the height the wall head and `RIDGE` put it, and each end of the
  house is shut:
  `elysium::tests::the_roof_meets_on_a_ridge_and_both_ends_are_shut`.

## Seven: a crossing leaves you looking at the way on, 2026-12-21

Jake's clip, `--go glass` and then straight at the ball: *either the
glass starting point needs to be on the other side or something needs to
change so that going through the ball doesn't land you staring at a
blank wall and not stairs.*

The numbers from the clip. He starts at z −24.3, the room's south end,
and runs north. The glass answers at −20.5. He lands at −14.5, keeps
holding forward, and stops at −10.9 against the north wall. Elysium's
copy of the stair comes up at −21.3, seven metres behind him.

The arrival was `placing(reaches).of(self.at)`: whatever the half turn
does to the point you were standing on. That is right about the
direction, which is why the yaw was left alone and why a note here says
it should be. It is a coin toss about the view. The rooms stand end for
end, so the far room's stair is at whichever end the reflection sends
you away from, and which end that is depends on which way you walked at
the ball. He threw the wall.

So all three crossings are one answer now, read off the room: come out
of the ball on the side the stair is, looking at it. The ball is behind
you, the way on is in front, whichever room and however you came.

That folds the door's own arrival in with it. The door had its own
answer, `home_again`, which was a spot beside the ball facing north, and
the reason written down for turning you there was that the door's far
side is one named spot in one room while the glass's is a reflection.
Both are now the same question. The flag that said which crossing was
running went with it, and so did the field it was kept in.

### The glass start stays where it is

His other option, moving `--go glass` to the other end, is the room
picture: `media/rooms/glass.png` is shot from the south end looking down
the columns at the ball on its plinth with the two plasma globes beside
it, and the shot and the landmark are one list. With the arrival read
off the stair, the approach no longer matters, so the picture keeps its
place.

### What the turnstile test was really asking

The first version of the new test asked `through` whether the arrival
looks back into the glass, which is what the door's test asked before
it. That proves nothing now. `through` wants you walking at the ball,
and this arrival faces directly away, so the answer is no at any
distance: it passed with `CLEAR` at nought. What `CLEAR` is for is the
turn, so the distance is the thing, and the control fires on it.

### Criteria

- A crossing puts you clear of the glass you came out of and looking at
  the stair, in both rooms:
  `elysium::tests::a_crossing_leaves_you_clear_of_the_glass_and_facing_the_stair`.

## Eight: the crop was a hedge, 2026-12-22

Jake, looking at a picture taken standing on the near shore: the wheat
reads as a solid hedge. Three things were doing it, and each is a
different kind of wrong.

**A stalk was one texel wide.** `EAR` was 128 and `thin` runs 0.007 to
0.012 of the picture, so `paint`'s `|off / EAR| > wide` test kept the
middle texel and nothing else. That is fine at forty metres and is a
blocky bar at one, because the cutout in `mesh.wgsl` is a discard rather
than a blend: a silhouette can only ever be as fine as the texture is,
and no amount of antialiasing in the picture would soften it. At 512 a
stalk is four or five texels and has an edge instead of a staircase.

**The ear was a bulrush.** `head` ran 0.24 to 0.36 of the picture, which
on a stand 1.05 tall is a head between 25 and 38 centimetres. A wheat ear
is eight to twelve. What that length cost was the head itself: over a
third of the plant, the fattening reads as the stalk tapering out rather
than as a seed head, so every stalk ended in a point and the crop had no
ears in it at all. It is 0.085 to 0.117 now, with six grain lobes up the
spike and nine awns fanning off it. The awns are most of what a wheat ear
looks like from twenty metres, and a bare spike is rye.

Shortening the head took a quarter off the crop's height with it, since
`top` is `stem + head` and the tallest stalk in a picture is what the
crop's height reads as. `stem` was 0.44 to 0.64 and is 0.60 to 0.88, so
`top` lands between 0.68 and 1.0 exactly as it did before.

**Every stand took the same gold.** `aim::ELYSIUM_WHEAT` exactly, for all
of them, so a hundred metres of crop was one flat tint however finely a
stalk was drawn. `WHEAT_SHADES` gives each stand its own sixth either
way, rolled from the cell's own numbers like everything else out here.
The alpha is left alone: `mesh.wgsl` cuts a texel out only on a draw
whose own alpha is a whole one, so dimming that would turn the cutout off
and draw the picture's empty half.

### And it moves now

The clouds breathe and the water has its chop. The wheat stood dead still
between them, and a still crop is the one thing in this place that says
it is a model.

`gust` leans a stand downwind about its own foot: two waves of different
length and speed so the crop never marches in step, over a bias, because
a crop under a steady breeze leans downwind and gusts about that rather
than swinging evenly either side of upright. Thirteen degrees at the top
of a gust, which on a stand 1.05 tall moves the ear by 24 centimetres.

The lean is taken about an axis across the wind in the ground's own
tangent plane rather than in the stand's. Each stand is spun its own way
about the upright, so a lean in its own frame is a crop blowing fifty
ways at once.

The frame at the shore is 12.61 milliseconds of work with a 95th at 12.89
and a worst of 13.47, which is inside the 16.67 a sixty-a-second frame
has.

### Criteria

- The crop is not one colour:
  `elysium::tests::no_two_stands_of_wheat_take_the_same_gold`.
- The wind runs across it rather than shaking it:
  `elysium::tests::the_wind_runs_across_the_crop_rather_than_shaking_it`.
