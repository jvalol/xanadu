# 0138 An orbit to ride

**Status:** implemented
**Date:** 2026-12-01

## Goal

A thing that goes round the world is at a place, not in a direction. The moon
is the one that exists, and the same ring can carry the camera.

## Why there is anything to fix

Jake, after spec 0137 put an atmosphere on the globe:

> a way to orbit as if a satellite. not just for the viewer but for actual
> orbiters. for instance the moon could feel less like a background image
> sliding around and more like an obloid or sphere orbiting the planet

He is describing what the moon is. `moon::at` gives a direction, `moon::off`
hangs it off your eye at eight tenths of what the camera can see, and
`moon::wide` draws it at a fixed angle across the sky. Everything about it is
measured from you. Walk and it comes with you. Fly out and look back and it is
still eight tenths of the way to your own far plane, which is now thousands of
metres, so it is a moon the size of a county keeping station beside your head.
It cannot pass behind the planet because it is never anywhere.

The three fades it has are the same fault paying rent. `SETS_AT` and
`SETS_OVER` exist so it has somewhere to go at dawn, which is what a planet
does for free once the moon is behind one.

## Behavior

**An orbit is a ring round the world's middle**: how far out it stands, how
far it leans, how long a lap takes and where on it the thing starts. `rides`
turns an hour into a place. That is the whole module.

**The ring leans rather than tilting from the equator.** The arcade stands on
the world's pole, so a body in the equatorial plane sits on your horizon all
day and never rises. Every ring here is a circle through the poles with a
lean on it, which is the path `moon::at` already drew and the reason the moon
rises and sets over the garden at all.

**The moon rides one.** `ORBIT` out from the middle, one lap a day, the lean
it had. Its size is worked out from `ACROSS` at the zenith from the arcade
rather than chosen, so the moon over the garden is the width across the sky
it always was, measured from the one spot anybody has ever looked at it from.

**Where it is in that sky does move, and that is the point.** A body at a
finite distance is not in the same direction as a body at infinity, and this
one is 2.4 planet radii out, so the parallax from the ground runs to
twenty-five degrees. It rises and sets at its own times now rather than at
the times a direction gave it, and walking a hundred metres across the field
shifts it against the hills by about seven. A moon that does none of that is
the background image Jake is describing.

**What that buys is everything the fades were standing in for.** The planet
occults it. The horizon forms stand in front of it. It has parallax, so
walking moves it against the hills by the little that it should. From the air
it is a ball out there beside a planet, which is the thing Jake asked for.

**The camera can ride one too.** `--orbit` puts the eye on a ring and carries
it round, looking at the world, with the mouse still free. It is a tool for
looking, like `--fly`, and it is the same `rides` the moon uses rather than a
second account of what an orbit is.

`./orbit` at the project root is the way in, beside `./stand` and for the
same reason that one gives: the root is where every command of Jake's is run
from. A number says how far out, and it shortens the day unless you say
`--day` yourself, a lap being a quarter of a day and a phase of the moon a
month.

**And off the ground you may tilt nearly to straight.** Jake, from a ring:
*up in the sky i have limited rotation with the up and down arrows*. The
pitch stops at seventy-four degrees, which is as far as anybody looks up at
a ceiling and is nothing like far enough out here: a ride is tilted
fifty-five degrees under its own horizontal and the world's middle is ninety
under it, so the thing you went up to look at could not be pointed at. A
flight stops at eighty-nine instead. Not at ninety, where the yaw has
nothing left to turn about and a look crossing it swings the whole view
round its own axis. A walk keeps the neck it had.

**The far plane has to reach it.** The camera's far is `field::sees`, which is
420 on the ground, and a body in orbit round a world 318 metres through is
further off than that from anybody standing on it. So the far plane is the
larger of what the sky stack needs and what the moon needs, and `field::sees`
itself does not move: the horizon forms stand at a share of it and growing it
would walk the hills away.

**A piece of that wall is as long as its curve allows.** `field::RENDER` is
how big one tile of the plaster is, six metres on any world. How long a
piece may run is a different question, about how far its straight middle
stands off the arc it stands in for, which is its own length squared over
eight radii. The two agreed at a radius of 318 and were written as one
number, so a world 670 times bigger was cut into 670 times as many pieces
while its flatter curve needed fewer: 53,606 of them at `--radius 213451`,
four instances of each pushed every frame, 215,000 of the scene's 231,000,
from an orbit where the whole building is under a pixel. Jake, playing it:
*the framerate is very jerky*. `field::wall_tiles` gives the piece its own
length, a whole number of tiles so its quad lines up with its neighbour's,
growing with the root of the radius so the standoff stays the centimetre and
a half it has always been. The fold between two pieces does not pick this;
`wall_laps` covers that at any length. Measured after: the frame's work went
from 16.78 ms to 8.04 ms against a GPU that was doing 2.4 either way.

**The flat world keeps the moon it has.** A ring round a world with no middle
is nothing, the same way spec 0137's shell was.

## The sun was behind the stars, 2026-12-01

Jake, after a lap: *i was there for a while and couldn't find the sun*.

It was drawn, and it was outside the sky. The sun hangs off your eye at
`moon::OUT` of `field::sees`, which is the share it takes in the stack the
sky used to be: the horizon at 0.35, the bodies at 0.80, the backdrop at
0.90. From a ring 1500 out, `field::sees` is 31,000 metres, so the sun hung
at 24,800. Spec 0137's star box stood at 2,570, and it is opaque, which is
the whole of how it gets behind the air. So the sun was ten times outside an
opaque sky.

**Three things read how far out the sky goes and each worked it out its own
way.** `sky::sky_reaches` says it once: the furthest of the air's far side
and the moon's far side, measured from your eye. The star box stands past
it, the sun hangs just inside the box, and the camera's far plane clears the
box's own corner, which is the thing that leaves black wedges when it does
not. From that ring the sun now hangs at 2,453 with the stars at 2,570.

**Both terms in `sky_reaches` are named even though the moon's always wins.**
Which of them is larger is a fact about two numbers that have nothing to do
with each other, and a single term is one fix away from being wrong.

## The moon had no phases, and could not have, 2026-12-01

Giving the sun its own light, per the engine's spec 0121, showed what the
baked face had been covering. The moon lapped once a day, which is the sun's
own rate, half a lap behind, so the angle between them never changed: a full
moon every night for ever. Spec 0065 says so in as many words, and `SUN_OFF`,
a sun put sixty degrees off where it really is, is the lie that bought the
face a terminator.

**Anti-sun at this distance is the middle of the planet's shadow.** So with
real light the moon was eclipsed at every hour of every day. Measured before
anything was built on it.

**The phases come from the lap, because this world does not turn.** On Earth
the moon rises daily because the ground under you turns and its own orbit
takes a month. Here the sun goes round a world that stands still, so the
moon's rising is its own lap and nothing else: it has to lap about once a day
or it would hang in the sky for days at a time. What makes the phases is the
little it laps slower than the sun, and `MONTH` is that difference said as
the thing a watcher sees. Twenty-nine and a half days, the real synodic
month, which at `sky::DAY` is a cycle every ten minutes.

Jake asked whether the sun should be the middle of all this if the orbits are
getting real. Nothing you can see tells the two apart: the engine's light
carries a direction and no place, so the shading is identical either way, and
from the ground the question is the old one about relative motion. The one
place it would show is from a ring, and there a lap a day is the honest
number anyway, Kepler putting a body at 2.4 planet radii round in hours
rather than in a month. What was wrong was never the rate. It was that the
rate was the sun's exactly.

**And the ring leans past the planet's own angular radius.** Six degrees of
clearance is none: thirteen per cent of every month was an eclipse, and since
the moon is anti-sun when it is full, the eclipsed nights were the ones worth
standing out in. At `LEAN` the clearance is 29.6 degrees against a planet
24.8 of radius from the ring, so the moon passes over or under the shadow.
That is why eclipses are rare on any world.

What it gives up is a full moon, the roundest it comes to being a thirty
degree gibbous. That is a gain: a full moon is a flat disc at which no crater
casts a shadow, which is spec 0065's own complaint about the real one looking
pasted on. There is always a terminator now and it is where the geometry puts
it.

**The flat world keeps the moon it had.** Its moon is a direction with no
place, so there is nothing for a phase to be of and no planet to put a shadow
anywhere. The lean and the lap that moved are the two the shadow moved, and
neither reaches the plane, so not one blessed picture of it changed.

## The heading was nobody's, 2026-12-17

A ride's framing is two numbers, how far down it looks and which way it
faces, and only the first of them was ever written: the second fell through
to the pose a plain run opens on, which was nought because the game opened
in the hall's doorway. Spec 0118 moved the opening out to the runestone,
and `--orbit` quietly swung sixty-six degrees with it and hung the planet
off the left edge.

So the heading is named beside the tilt now, and it is not the nought it was
by accident. Seventy degrees, picked off four renders: the limb lies down
the left of the frame, the moon is in the black clear of the help plate, and
the lit ground sits on the terminator. Nought is the planet in the top
corner and a diagonal.

**No test holds this**, and that is worth saying rather than leaving. Both
arms are inside `Arcade::new` and read the command line, which a unit test
here cannot set, so what catches the next one of these is that the two
numbers are written together with a reason.

## Acceptance criteria

- An orbit puts a thing at its own radius from the world's middle, wherever in
  its lap it is. — `orbit::tests::a_thing_in_orbit_keeps_its_distance`
- A lap comes back to where it started and goes round once in its own
  time. — `orbit::tests::a_lap_comes_back_to_itself`
- A ring that takes longer over a lap is further behind at every hour and
  not only inside the first
  day. — `orbit::tests::a_ring_that_laps_slower_is_further_behind`
- The moon is drawn the same width across the sky from the garden as it was
  before it had a place to be. — `moon::tests::the_moon_over_the_garden_is_the_size_it_was`
- It stands clear of the air, so nothing of spec 0137's is drawn through
  it. — `moon::tests::the_moon_orbits_outside_the_air`
- The camera sees past it from anywhere it can be seen, and the stars stand
  past both it and the
  sun. — `moon::tests::the_far_plane_reaches_the_moon`
- A month runs it through its phases, and its ring clears the planet's own
  shadow by more than the planet's angular radius, so it is never
  eclipsed. — `moon::tests::a_month_takes_it_through_its_phases`
- A run off the ground tilts nearly to straight and a walk keeps a walker's
  neck. — `tests::a_flight_tilts_further_than_a_walk`
- The moon keeps its face to the planet, from wherever you are
  standing. — `moon::tests::one_face_keeps_to_the_planet`
- And its far side is baked, since tidal lock turns it toward anybody
  outside its ring. — `moon::tests::the_far_side_is_there_to_be_seen`
- On a ball the ground reaches your own horizon and no further, however
  high you stand. — `field::tests::on_a_ball_the_ground_stops_at_the_horizon`
- The shell's cover closes at a whole turn and each of its poles is one
  value. — `garden::tests::the_shell_s_cover_has_no_point_to_drain_at`
- The field's wall was drawn in pieces that lie on the curve, each
  standing the same distance off the arc on any world. Spec 0274 took that
  wall out: what is left in its plane is the garden's own west wall, seven
  metres a piece, where the sagitta is four centimetres and a whole box
  lies on the curve well enough.
- A flight is stopped by what it meets and still goes wherever it is
  pointed. — `walk::tests::a_flight_is_stopped_by_what_it_meets`
- The field is the field however far out you walk, the sky reaches it, and
  it is not the room behind the
  wall. — `tests::the_field_is_the_field_however_far_out_you_walk`
- A baked crown is the sprigs it replaced, and the shades it is bucketed
  into cover the ones `sprigs`
  gives. — `garden::tests::a_crown_is_the_sprigs_it_was`
- Driven: it stops at the ground, and god mode does
  not. — `tests::a_flight_stops_at_the_ground_and_god_mode_does_not`
- And it moves as the direction does, there being no map under it to have a
  seam. — `garden::tests::the_cover_moves_as_the_direction_does`

### Verified by hand

- **Standing in the garden at night**: the same moon in the same place at the
  same size, which is the whole of what this must not change.
- **`./stand far`**: a ball in orbit beside the planet rather than a disc
  pinned to your view.
- **Walking under it**: it moves against the hills rather than with you.

## The moon was lit twice, 2026-12-01

Jake, from a ring: *the moon looks like it's being lit by two light
sources*. It was. Its face was baked with the light already on it, per
`moon::face`, and pushed with `push_textured`, which is a lit draw: the
shader works out `base * (glow + ambient + diffuse * lit)`, so the engine's
own sun landed on a surface that had a terminator painted into it.
`sky::gives_off` divides the ambient out and has nothing to say about
`diffuse * lit`. On the plane it never showed, the moon being a night thing
there and the sun under the horizon when it is up.

Pushing it as a glowing surface does not fix it: `glow` adds to the room's
terms rather than replacing them, so what the engine offers is a surface
that owes the room less and not one that owes it nothing.

**So it is lit by the engine now.** The albedo is `ground`'s own colour with
the bend on it, and the shape is a normal map off the same height field,
with the cosine of the latitude in it because a column step is a whole
parallel at the equator and nothing at the pole. What it gives up is
`how_lit`, which scatters back the way the light came and is why a full moon
is a disc of one brightness rather than a shaded ball. The engine's is
Lambert. Jake's call, asked with that cost named.

**It took three things to be possible.** The engine's spec 0121, so a sun
that stays on has somewhere for night to come from; the sun staying on, so
there is a light at all when the moon is up; and the month, so the moon is
not sitting in the planet's shadow when it gets one.

**And only on the ball.** A plane's sun is still turned down for the hour,
so a moon the engine lights there is a moon with no light on it at night: a
dull disc a shade brighter than the sky, which is what the first build drew.
That one keeps the baked face, and `moon::face`, `how_lit` and `SUN_OFF`
keep it.

## And it keeps its face to the planet, 2026-12-01

`turned` kept the near side to the eye, which was honest while the light was
baked for a face that points at you and stopped being honest the moment the
engine lit it. A body on a ring keeps its face to the planet, which is the
one thing about the real moon that everybody would notice, and `turned`'s own
note has said so since spec 0065. Turned to the eye instead it swung as you
flew round it, so the seas stayed centred on the disc from everywhere.

So `facing` says where the near side looks: at the world's middle on the
ball, and at you on the plane, where there is no middle to look at and the
face carries its own sun.

**Which meant baking the far side.** `DRAWN_OUT` wrote three quarters of the
picture flat, on the argument that the far side is never seen. That is true
of a moon that turns to face you and false of one that does not, so
`drawn_out` is the whole sphere on the ball. Measured before it was changed:
82 to 95 milliseconds a picture against 96 to 101, which is 25 milliseconds
at load for both of them.

### Verified by hand, and not

The lock is held by `one_face_keeps_to_the_planet`, which asks it from four
places to stand, and the far side by `the_far_side_is_there_to_be_seen` with
the hundred put back as a control. Neither was checked by eye: the moon's
hour drifts with the month now, so finding it in a frame is no longer a
matter of picking a clock.

## The orbit stuttered, 2026-12-01

Jake, riding one: *the orbit looks stuttery*. Measured with the frame
readout at 1600 metres out: 25.1 milliseconds of work a frame against 8.9 on
the GPU, a 95th at 55 and a worst at 57.5, which is a frame taking four
times as long as its neighbours and is what a stutter is.

**The field grew with how high you stand.** `field::reaches` is
`GROUND_REACH.max(y * ABOVE)`, because a plane has an edge and a bigger
plane puts that edge further off: its own note says so, and spec 0136 took
the far range out for the same reason a ball does not need it. `cells_round`
walks a square of cells to that reach every frame, so from 1600 up it walked
sixteen kilometres of field, sixteen million cells, over a world two
kilometres round.

**On a ball it is your own horizon.** Nothing past it is there to be drawn
however high you stand, and the horizon from 1600 up is 447 metres, which is
twelve thousand cells: a factor of twelve hundred and fifty. On foot the two
agree, a horizon of 33 metres being under `GROUND_REACH`, so nothing about
standing in the field changed.

Measured again at the same height: 16.0 milliseconds of work, a 95th of 23.3
and a worst of 23.9 against a mean of 16, which is a frame time with no
spike left in it, and 19.0 milliseconds between frames against 32.4.

## It still stuttered, 2026-12-01

Jake, after the field was bounded: *there is still stuttering in orbit*.

**The readout was measuring itself.** The first numbers came from `--cost`,
whose overlay pass is 5.5 to 7.8 milliseconds of the frame it is reporting
on. Timed without it, the work was 9.4 milliseconds and steady, not 16 with
a 95th of 23.

**And this display is 120 Hz**, so the budget is 8.33 milliseconds and not
16.7. Asked of the window server rather than assumed. Nine point four
against eight point three is every frame missing, and missing unevenly,
which is what a stutter is: the frame's own work had almost no variance in
it and all the swing was the wait for the display, which `worked` already
subtracts.

**Where the nine went**, timed by splitting the frame: update 0.4, draw 6.0,
render 3.0. Of the draw, the field was 4.7, and of the field, walking the
cells was 0.02 and the trees were 3.9.

Two of those were the same fault. A thing worked out every frame that never
changes.

- **A tree's shape is its kind's.** `garden::limbs` and `garden::sprigs` each
  run `masses` and collect, so drawing one tree built four vectors and ran
  the crown twice, eleven hundred times a frame, for three possible answers.
  Worked out once at load: 0.6 milliseconds.
- **A cell's trees are the cell's.** `field::trees` rolls them off the cell's
  own seed and asks `field::open` of each, which is the building, the bridge,
  the stone and the way to the village, none of which moves. Kept the first
  time a cell is asked for: 1.4 milliseconds.

That is 9.4 down to 7.8, which is inside the budget.

**The keeping is the ball's and not the plane's.** The round world's reach is
bounded by your own horizon and so by the world, 62,500 cells in a whole lap.
A plane's grows with how high you stand, so from 1600 metres up this would
have tried to keep sixteen million cells, and keeping them is worse than
working them out. The plane goes on working them out. Watched for a minute in
orbit, the resident set settles at 451 megabytes and stays there.

**One guess that was wrong, written down because it was measured.**
`field::kinds` builds its three trees into a `Vec` and was being called once
a candidate tree, which looked like the cost and was not: making it an array
and hoisting it out of the loop moved nothing at all.

## The clouds drained at the far pole, 2026-12-01

Jake, from a ring: *the clouds on the planet look like they're draining at
the south pole*.

Spec 0137 laid the cloud on the shell as a disc, `shell_at`, which is the
Lambert equal-area projection and was chosen for a real property: one texel
is one patch of shell wherever it falls. What a disc cannot do is close.
Its whole rim circle maps to the single point opposite its middle, which on
this world is the pole under the arcade's feet, so every meridian brings a
different texel to the one spot. That spec called it a comb and named it the
price of equal area, written when nobody could get far enough out to look at
it.

**There is no map that closes**, so the cloud stops coming from one. The
cover is value noise in three dimensions asked at the direction, which is
continuous over the whole ball by construction. The picture is then only
somewhere to put it: longitude against latitude, where the seam at a whole
turn closes because both sides ask the same direction, and each pole is a
row of one value rather than a scar.

**Hashed and not stored.** A lattice in three dimensions is 28 megabytes at
the finest octave where the flat one's was two, and a hash gives the same
value for the same point every time, which is all a grid was for.

**The shell stops sharing the dome's picture**, which is what Jake was told
this would cost. They are two surfaces with two jobs: the dome is a backdrop
you stand in the middle of, where a disc is right and its far half is never
seen, and the shell is a ball you can get outside of. `shell_at` is gone with
the sharing.

**The map is kinder to the arcade than the disc was**, which was not the
point but is worth having. Longitude against latitude crowds its texels
toward the poles, and the arcade stands on one: the sky anybody actually
stands under is the top eighteen per cent of the rows and every column of
them.

## The line across the sky was a garden wall, 2026-12-01

The one Jake had been seeing from the air since the ring existed: a thin
pale line, dead straight, crossing the whole frame and tangent at the
arcade.

**Found by asking the engine.** Every guess about it had been wrong, so the
scene was made to list each instance in a frame with a scale over 300
metres, and it named itself:

    mesh 1 at [-19.1 2.1 -750.7] scale [0.5 4.2 1515.0]

Half a metre thick, 4.2 high, which is `garden::HIGH`, and 1515 long. On the
plane at 600 metres up it was 6000 each way, twelve kilometres of wall.

`field::wall` is what stops you walking off the world past the garden's own
ends, and its note says it "runs the whole length of the ground rather than
the length of the garden" and "ends where the ground does". That is right on
a plane and cannot be right on a ball: it is one axis-aligned box, and a
straight box 1515 metres long on a world 318 through leaves the surface,
stands 250 clear of it at each end, and carries on tangentially into space.
Tangent at the arcade because that is where the box touches.

**Half of this was already fixed.** Spec 0136 cut the wall's own collider to
the patch you stand on, per `field::walling`, and placed each piece with
`world::stands_at`. The drawing never got the same treatment.

**One plaster tile a piece.** `wall_pieces` cuts each run into pieces of
`RENDER`, which is the length the plaster is tiled at, so every piece on the
wall wears the same quad and there is one mesh rather than one a piece. Six
metres on a radius of 318 stands a centimetre and a half off the arc at its
middle.

**And they overlap, because pieces that meet exactly meet at an angle.**
Each is turned to the up at its own middle, so consecutive ones fold by
their own length over the radius, and the fold opens a wedge: nothing at the
pivot and the wall's height times the angle at the top. Eight centimetres of
daylight through a stone wall every six metres, which the first build drew
and a picture caught. `wall_laps` is that opening, and a face buried inside
another solid is hidden rather than fighting.

The collider is untouched: it goes on reading `wall` and cutting it with
`walling`, so what stops you is what always stopped you.

## Flight was god mode all along, 2026-12-01

Jake: *the fly command lets the user go through surfaces, i propose that
should be god mode. fly should respect things like the ground or objects,
but still able to go up and around in space.*

Spec 0041 describes flight as the walk with the three things taken out that
make it a walk: gravity, the body's radius, and the floor. Taking the radius
out took the walls with it, which was never the point of any of the three.

**So flight keeps the radius.** `walk::flies` is the slide and nothing else:
no gravity, no step, no sticking to the ground, and a wall is still a wall.
`world::flies` wraps it the way `walked` wraps the walk, into the frame you
are standing in, with the one difference that the wish is not flattened. A
walker's up is the floor's job and a flyer's up is the whole of how it gets
anywhere.

**Its own filter.** `in_the_way` keeps a box only if its top stands over
your feet, which is the right question for a walker and the wrong one for a
body coming down on something: the floor you are about to land on tops out
just below your feet, so it would be dropped and you would sink through it.
Flight keeps whatever the body can reach this frame, in any direction.

**And what was taken away has its own name.** `--god` is flight that goes
through what it meets, which is what `--fly` was. It flies, a body that
falls through the floor being no use for looking at anything.

## A panel of stars in the field, 2026-12-01

Jake, standing out in the field: a black panel with stars on it and the word
Neptune, past the building. That is spec 0015's solar system, which lives in
the room behind the hall's end wall and is the thing spec 0011 says nobody
is supposed to know is there.

Two faults, and the first hid the second.

**The building thought the field was the baths.** `noise::room_at` reads the
building's own plan, where `y` is the height over the hall's floor and the
first thing it decides is which storey you are on. Six places asked it and
every one handed over a world position. On a world that curves those are not
the same: sixty-five metres out the ground has fallen six and a half metres
under you, which it read as a storey down and answered `Baths`. A roofed
room, so the sky stopped reaching the open field, which is why the first
look at this came back black at noon. `Arcade::my_room` flattens once and
the six ask it.

**And the room behind the wall is a half space.** `behind::inside` is
bounded above and not along, on purpose and for reasons its own note gives,
so the field running north past the hall's reaches satisfies it: out on the
grass it said yes and the room drew itself, sun, lamps and planets. The
footprint is the half that `behind::in_the_room` already adds, and
`Arcade::behind_the_wall` is where the four callers ask it now, flattened
for the same reason `my_room` is.

### What this did not fix

`looking_from` raises the eye along `over`, which is world `Y` unless you
are riding. Eighty metres out from the arcade that is not the way up, so
every question asked of the eye is asked somewhere the ground is not under
it. That is spec 0136's pose frame, which is still on its own list, and it
is why the half of the test that stands inside that room is the plane's.

## A tree was fifty instances, 2026-12-01

Jake: *it stutters when trees start to appear*.

**Not a hitch, a step.** The cells kept by the fix above sow two to twenty a
frame after the first, at three tenths of a millisecond, and the frame time
with trees in view has no spike in it at all. What it has is a level: over
the 8.33 milliseconds a 120 Hz frame gets, and over it for as long as the
trees are there.

**A tree is thirty-five sprigs, six limbs and a trunk.** At 2,847 trees in
frame from a ring that is 101,000 sprig instances and 14,300 limb instances
a frame, which at about forty nanoseconds an instance is the 4.7
milliseconds the trees were costing.

Every one of those sprigs stands at a fixed place, turn and size inside its
own tree. What differs between two trees of a kind is one transform: where
it is rooted, which way it is turned, and how big it is. So the crown and
the limbs are baked into meshes per kind and a tree is a handful of pushes.
The field goes from 5.92 milliseconds to 1.76, and the frame from about 9.4
to 5.2.

**What it costs is the shade.** A sprig carries its own, from 0.80 to 1.08,
and that is what gives a crown depth rather than reading as one cut-out
shape. An instance carries one colour, so a baked crown can hold only as
many shades as it is cut into meshes. Four, which is a step of seven
hundredths where it was a ramp.

Jake's call, asked with the pond's own picture beside its reference: bless
them. Three tests moved, six pictures in all, by 3.2 per cent of the pond,
1.6 of the bridge and 0.3 of the skies, every bit of it shading inside the
leaf clusters.

Eight buckets were measured in case a gentler step was worth it. It is not:
1.97 milliseconds against 1.76, and the pictures move about as far.

## Out of scope

**Relighting the moon.** Its face is baked with the light already on it, for a
face that points at the eye, and `turned` keeps that true by turning the body
to look at you. A real body in orbit keeps its face to the planet instead, and
once you fly off the planet those are different directions, so the terminator
stops changing as you go round it. The fix is an albedo and a bump map lit by
the engine, and what it costs is the Lommel-Seeliger scattering `how_lit` does
by hand, which is why a full moon is a disc of one brightness and not a shaded
ball. That is a question about how it should look, which is Jake's.

**The film's hour.** The clip's outdoor shot looks west at a moon that
parallax has put on the skyline, so `tour::tests::the_clip_looks_at_the_moon`
fails with the round flag on. Jake, asked which lever: keep the ring at 760.
It is where its own reasons put it, the ball being 24 per cent of the planet's
radius against the real moon's 27, and the measured alternative was a ring
from 1010 out where the ball is 38 per cent and reads as a companion world.
So the film's hour is a question about the film, and it waits with spec 0136's
nineteen round pictures.

**The sun as a body.** It is a direction that drives the whole day's lighting
and it is supposed to be unreachably far. A ring for it would be a ring the
far plane could never hold.
