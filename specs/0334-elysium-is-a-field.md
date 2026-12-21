# 0334 Elysium is a field

**Status:** draft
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
that holds it. This one is the brief and holds none of its own, so it
stays a draft until all three pieces are in.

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

So the crop thins with distance: full to 24 metres, down to a fifth of
that by a hundred. Thinner and not smaller, because fewer stands grown
bigger is a crop that swells as you walk towards it, and invisible
because the ground is already the crop's colour. Continuously, because
in steps a cell gains forty stands at once thirty metres out, which is
a patch of ground growing a crop while you watch. 7.38 ms now, with
the worst frame at 8.87.

### What this does not do

The light is sidelight and the crop is gold facing the sun. Facing
away from it the frame is violet and the wheat is the only warm thing
in it, which is what an evening is and is not something an hour can
fix.
