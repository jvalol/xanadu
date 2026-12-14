# 0124 The street is laid in fans

**Status:** implemented
**Date:** 2026-11-21
**Built:** 2026-11-21, in four rounds, one of which was taken back out.

## Goal

Jake, with two photographs: the stones should arc in pattern like the first,
and the second is how the texture, depth and colouring should imitate. And
before that: make the cobble stone more impressive by adding depth, thickness,
mipmaps, with the lighting making the grooves between the stones deep.

## Behavior

**Fans, by way of courses and back.** The street has been
Segmentbogenpflaster since 2026: the stones run on concentric arcs about a
middle, `ARC` apart, and where one fan runs out the next begins. Jake called
it algorithmic twice. First as bullseyes, when every middle sat on the
centre line. Then, with the middles on a wandering grid, as the lines where
one fan meets the next, which are real: two fans a row apart share the
ground halfway between their middles, a grid of middles makes a grid of
those lines, and wander slides a line without bending it. Looking down the
street you saw five or six running to the end.

He then sent three photographs of what he was after, none of them a fan, and
the street was laid in courses for an afternoon. That was reading a texture
reference as a layout reference, and it was wrong: *texture lighting and
depth work, cobblestone usually has a circular pattern to it.* The arcs came
back and the stones stayed as the courses had left them, which is the half
of that afternoon worth keeping.

**A fan is a whole disc and the rows in front are laid over it.** A spot
belongs to the last row that still covers it, so what cuts a fan off is the
next row's own arcs: every boundary on the street is somebody's arc, which
is the scallop, and nothing on it is straight.

Barring a fan from the ground behind its own middle was the first answer to
the bullseyes, and it draws a straight joint along the street at every fan's
own line: half a disc has a flat side and a row of them puts all the flat
sides on one line. Jake read that off the street three times, the last of it
as *vertical seams along the ordering of stones*. The bar is gone and the
order of the rows does the same work without a straight edge.

**`REACH` is how much of a fan you see**, in cells. At one cell the next row
starts where the fan ends and you see whole targets, which is the look he
called algorithmic. At two the next row covers everything but a crescent on
the back of each, so no keystone is ever on show. At 1.45 a fan keeps about
two thirds of itself, keystone and all, which is what a laid street looks
like.

**And `ARC` is how big a fan is**, which is how small the stones look. A
stone is `SETT` wherever the fan is, so a wider fan is not bigger stones but
more rings of them, and the street reads finer. Jake picked 1.3 over 1.15 off
two pictures. The street keeps the floors' own shininess rather than a
shininess of its own: a figure was split out to take the gloss off the wet
look he named, and the look he then chose was the glossier one, so the figure
went back.

**And the walk has to be deeper than the reach.** A fan whose arc crosses
this spot can have its middle two cells away across the street, and a fan
outside the walk contributes nothing at all, so it drops in and out as the
spot crosses a cell line and takes the answer with it. The walk was two rows
deep against a reach of 1.45 and the street carried four hundred-odd creased
texels; at six rows it carries none. Every one of the three creases chased
in a day was this, in one form or another.

**Depth inside a fan, and not the plain distance.** Two fans of a row
ranked by distance part their ground on the line halfway between them, which
is dead straight for as far as the two of them reach. Ranked by how far
inside the arc the spot is, the line is where `far` differs by what `reach`
differs by, which is a hyperbola about the two of them, and the fans vary
enough in reach for it to be a visibly bent one. The same number does the
seam and the fallback, so a spot no fan reaches takes the one it is least
far outside of, and the three agree where they meet.

**What carries the street is the stones.** A fan carries itself, the arcs
being the pattern and the stones the filling, which is how the stones came
to be flat tiles with a dome on them. Each one takes its own angle off level
(`TILTED`), its own pitted face (`GRITTY`), a crown worth `DOMED`, and a
grey spread wide enough to put a near-black stone beside a near-white one.
The joint is darker than the palette's own and a stone is darkest at its
edges, which is the occlusion of the slot it sits in.

**What carries a coursed street is the stones.** A fan carries itself: the
arcs are the pattern and the stones are filling. Courses have no pattern to
hide behind, so each stone takes its own angle off level (`TILTED`), its own
pitted face (`GRITTY`), a crown worth `DOMED`, and a grey spread wide enough
to put a near-black stone beside a near-white one. The joint is darker than
the palette's own and the stone is darkest at its edges, which is the
occlusion of the slot it sits in.

**A hand across.** The setts came down from 0.28 to 0.20 and the street's face
went up from 2048 by 512 to 4096 by 768, so a stone is fifteen texels and can
carry a dome and a joint. Twelve megabytes, built once at load.

**Each stone its own.** A grey of its own and a hue of its own, warm or cool,
rather than one grey varied in brightness, which reads as one stone cut up.
And a joint of its own width, a third either way, because a fan laid off one
arithmetic is a moulding rather than stones somebody set by hand.

**The depth is in the colour.** A stone falls away toward its own joint. This
engine has neither normal maps nor occlusion of any kind that this building
uses, so that is the closest it gets, and the cost is that it does not move
when the sun does.

**And a kerb.** Sandstone, a hand proud of the paving, either side. What it is
for is that a groove says a sett has a top and a kerb says the whole street is
a course of stone laid on the ground rather than a pattern printed on it.

## What was tried and taken back out

The street was laid as a `MeshData::surface` at three cells to a sett with
every joint sunk into it, so the sun would shade the grooves itself the way it
shades the garden's water. It came back as bright streaks down the street.

One real fault came out of that and is worth keeping: `MeshData::surface`
takes `u` crossed into `v`, and x crossed into z is minus y, so laid the
obvious way round every normal on the street pointed at the ground. Fixing it
did not fix the streaks. A groove of four millimetres then drew pixel
identical streaks to one of thirty five, which rules out the angle the walls
are lit at, since that differs by a factor of seven, and points at the mesh's
own normals or at how its texture registers on it. The street is a flat quad
again and the attempt is written into `sett_at`'s doc so the next person does
not repeat it.

**Mipmaps were already there.** `TextureData::from_pixels` builds the chain on
the way in, so the street's face has had them since spec 0096 laid it.

## Acceptance criteria

- The polished lines the wheels run in are darker than the stone beside
  them. — `village::tests::the_track_is_worn_where_the_wheels_run`
- And the street reads as stone rather than as the earth it was paved over,
  by its hue, since the earth and the joint are within a thousandth of each
  other in red. — the same test

### Verified by hand

- Whether it reads as the first photograph's fans. It does from close and
  less well down the street, where the ring joints cross the view and the
  radial ones run away along it, so the arcs read and the stones inside them
  read weakly.
- Whether the stones read as the second photograph's. Not yet, and the reason
  above is most of why.

## Out of scope

- **Normal maps and occlusion**, which are the two things that would answer
  the depth properly and are the engine's to add rather than this room's.

## The fans were targets, and the stones were not stones

Jake, 2026-12-13, looking down the street: *the cobblestone and the plates
don't feel natural, overlapping concentric circles feel to a human as
algorithmic.* He is right about both and about the word. Three faults, each
found by the one above it.

**The fans were five and a half metres across, every centre on the centre
line.** That is not a fan, it is a target: the rings ran out to the kerb,
so what the street wore was circles the size of a cabin. They are 1.3 now
and laid on a grid rather than in a row, which is four rings before the
neighbour takes over, and a ring of four or five stones rather than of
forty. The centres wander off their cells and the stones of one fan are
not the size of another's, because a grid laid dead straight is one fan
stamped out and the eye finds the stamp before it finds the stones.

**A spot takes the nearest fan behind it, and not simply the nearest.** The
nearest owns the whole ring of ground about itself, which is a bullseye,
which is what he named. A street is laid open one way, so the row ahead
nests into the scallops this row leaves. A price per metre ahead was tried
first, on the argument that a price starting at nought is continuous where
a bar is a cliff: it is continuous and it does not lay a fan, and the
street went back to targets.

**A stone's width in angle was reckoned off the spot's own radius.** That
is the one that had been there all along. `sett / far` changes as you cross
a stone, so the radial joints were spirals rather than radii and which
stone a texel belonged to changed every second texel going outward. A ring
holds a whole number of stones now, reckoned once off its own middle, and
`sett_at` answers the same question at every texel of one of them.

That last one is also the answer to a weight this spec put in on purpose.
The radial joint used to count for three quarters of the joint round the
arc, on the argument that a street is looked down and a joint running away
along the view is not seen. What it was really doing was hiding noise: the
weight is gone and the stones read.

**Found by the street's own test**, which is the part worth keeping. The
spiral joints showed up as a stone's middle leaning 52 out of 128 where the
dome alone is worth three, and the test had been passing for as long as the
joints were too weak to see.

The test that holds the joint walls no longer works any of this out for
itself. The centres wander and the stones of one fan are not another's, so
it asks `fan_at` where a real one is and `sett_at` which way round is the
middle of a stone.

## The lattice

Middles on a grid a cell apart each way, jittered by a third of a cell, is
still a grid: Jake read it off the street as a clear grid pattern. A third of
a cell does not hide a lattice, and the street's own test says how much more
is available. Past `FAN_WANDER` of 0.40 a fan boundary starts passing through
the middles of stones rather than between them, which is a crease across a
stone's face and reads as a stone leaning 97 out of 128.

So the wander goes as far as the test allows and the rest of the work is done
by size. A row of equal bullseyes is what the eye picks out as a lattice, so
the fans vary in reach by nearly half a cell and in stone by a fifth, which
makes big fans and small ones in the same row and no two boundaries alike.
Neither touches the lean, because both leave the boundaries where they are.

**And a spot no fan reaches takes the one it is least far outside of.** It
has to take something, or it comes out as joint rather than stone, which the
first build of this drew as a black wedge a metre across. Ranked by the plain
distance, the choice jumps the instant the last fan stops covering the spot,
because a covering fan is picked by its row and an uncovered one by its
distance, and those pick different fans. Ranked by how far outside the arc
the spot is, the fan that was covering it is still the answer at nought.

## The ray a fan closes on

`atan2` answers between minus pi and pi, so a ring's stones are numbered from
that ray out. `count` is a whole number and `step` is a whole turn divided by
it, so the stone that straddles the ray is one stone whichever side you
reckon it from: its two halves agree on where its joints are and how high it
stands. What they did not agree on was its name, which is what the colour,
the tilt and the growth are all drawn from, so the stone came out in two
colours with a straight joint between them, and that joint ran from the fan's
middle to its last ring. Cutting it as a joint was the first answer and it is
the seam; naming it once, by the stone's number within the ring, is the fix.

## A stone's top is flat

The crown ran as the square root of the distance in from the edge, which is
a dome over the whole face: lit, every stone is a pillow and the street is
quilted. A cut sett is flat on top with its arris worn back a centimetre or
two, so the light is one tone across the face and turns over in the last of
it. The crown is a smoothstep over the outer third instead, and the colour's
own darkening at the edge follows the same curve rather than a second one.
Too narrow a shoulder and the arris lights up as a white outline round every
stone, which is glass and not granite.

## No two stones the same, and the face of them rock

Jake, with the fans laid right: *the stones should be irregular in shape,
they should lay naturally*, and then *the stones need to look less like tile,
and more like rock*.

**The shape comes from bending the ground, not from wobbling the stone.** A
ring cut into a whole number of equal steps is a ring of identical stones. Give
each stone its own wobble and the two stones either side of a joint disagree
about where that joint is, which is a step in the street and not a joint. Bend
the coordinate the whole pattern is reckoned on instead and both sides read the
same bent ground: the joint stays one line, and the stones come out their own
widths and depths with edges that are not quite radii. One bend on the radius
and one round the arc, the second in arc length so it is the same wander at the
last ring as at the keystone.

The wander comes round over about two stones. Tighter and a stone's own edges
crinkle rather than the stone being a different shape. The amplitude stays
under about half the span, because a bend steeper than one to one folds the
ground over and turns a joint inside out.

**The face is three octaves and not one.** A single octave at four centimetres
is under two degrees of lean, so a stone still returns the sun as one flat
plane, which is exactly what a tile is. Half a stone down to a fleck breaks the
highlight instead of dulling it, which is the difference between rock and a
dull tile. No two stones bed to the same height either, faded out at the joint
for the same reason the tilt is, because a street whose tops all average level
is a plane with stones drawn on it.

**And the colour is mottled as well as flecked.** One grey from edge to edge
reads as a made surface however rough the outline is. Rock is banded at a
hand's width and pitted at a fingernail's, so this is two scales.

**The depth is painted, because at noon it cannot be lit.** Jake, of the
street beside an older picture of it: *something got lost between these two,
the moss and lichen is fine, but the stones became flat*.

With the sun overhead a chamfer on a stone changes the diffuse light by about
a tenth, and the specular by a factor of ten over the same few degrees. So at
that hour almost all the depth in a stone is its highlight, and *too glossy*
and *flat* are one lever pulled two ways. What is not one lever is the
occlusion in the colour: a stone two fifths as bright at its edge as at its
crown is dark there whatever the sun is doing, and that is what carries the
shape now. The highlight sits on top of it at full strength and a pinpoint,
which is a crest rather than the sheet he called wet.

The street went to a tenth of the sun first, which flattened it, and the
engine grew `push_bumped_surface` to allow that. It is back at about a third,
for the stipple below.

**A pinpoint lands on scattered texels, which is the stipple.** Jake found it
in a clip, along the joints. A joint wall drops 19 millimetres over 20, so it
sweeps forty degrees in two or three texels and somewhere on it the sun is
always square on: the catch is thinner than a pixel and takes isolated ones.

Widening the lobe makes it worse, measured at the spot his clip stopped at:
608 blown pixels at a pinpoint, 986 at a lobe twice as wide, 1532 at five
times. A wider lobe lights more of the wall. What dims them is the strength,
in proportion, 389 at six tenths and 197 at a third, and a third keeps the
crest the depth is read from. The finer picture made this worse before it was
found: twice the texels is twice as many places for a sub-pixel highlight to
land.

The real cure is a lobe that widens where the normal varies within a texel,
which this engine has no term for. If the stipple comes back at another sun
or another hour, that is the thing to build, and the strength is the dial
until then.

**The glint is a pinpoint and the painted dome is small.** On the floors' own
shininess, which is a broad lobe, every rough stone wore a bright sheet and the
street read as wet plastic: the roughness smeared rather than caught. The
painted dome went with it, from a half of the stone's brightness to a quarter,
because a stone painted bright in the middle and dark at the edges is a pillow
whatever its normals say.

**A shininess is not a unique anchor.** Four renders in a row showed no change
to the street because the edits were landing somewhere else: one `sed` for
`aim::DULL` at one indentation rewrote twenty five unrelated surfaces across
the building, the clock's wheels and the cellar floor among them, and left the
street alone. Anchor on the push, not on the argument.

## The grain is as fine as a texel, and the bake is what decides that

Jake: *maybe the stones need some level of graininess or roughness, like they
were actually taken from the earthen ground. As they are, they seem
polished.*

The grit was already there and could not be seen. The street is 72 metres on
one picture, so at 4096 texels along, one of them is 1.76 centimetres and
1.29 across. Every octave of roughness finer than that was averaged away in
the bake before the sun ever saw it, which is why three octaves read as one
and the stones came out polished.

**So the picture went to twice the size each way**, which is 0.88 centimetres
along and 0.64 across, and the roughness gained an octave at the texel. That
is the end of it: a grain finer than a texel cannot be drawn, however fine
real grit is, and the honest limit on this street is about a centimetre.

**And most of the grain is in the colour, not the normals.** A normal that
leans at the texel catches the pinpoint highlight and the near stones come
out frosted with white flecks. Colour grain carries the same roughness and
throws no light, so the shares went that way: the finest two octaves of the
normals came down and the colour's grain went up.

**Twice the size costs less than half what one size used to.** The two bakes
ran a row at a time on one thread, which is three million calls of `sett_at`,
each walking six rows of fans. Handed out a band of rows to each of the
machine's hands they are ten times faster, measured: at 4096 by 768 the face
went from 2.56 seconds to 0.25 and the bumps from 2.47 to 0.24. At 8192 by
1536 the pair take 2.3 seconds against 5.05 before, so the street is twice as
fine and the launch is quicker. `./stand` rebuilds before it runs, so this is
in Jake's own loop and not only in a test.

The pair of pictures is about 134 megabytes with their mips, which is the
price of this and the thing to look at first if that ever matters.

## The stones have thickness, and it is a dial

Jake: *stones are missing thickness, depth, they seem too shallow.* Then:
*make the thickness of the stone a lever, randomised a bit between each, but
I want control over how thick they seem coming out of the ground so I can
play with it.*

**The street is read in relief.** A bump map tells the light where a surface
faces and tells the eye nothing about where it is, so every stone sat exactly
in the plane of the quad it was painted on and slid with the surface instead
of against it. The engine's spec 0144 built the cure a week ago for the hot
tub's foam, which turned out not to be able to use it; this street is the
first surface in any game to ask for it. A ray that comes in at a slant now
enters the height field at one place and meets its surface at another, so the
texel you see is not the texel under your pixel, and the two part further the
more edge on you are. That parting is the whole of what reads as thickness.

**`THICK` is the dial.** How far a stone stands out of the ground, in metres,
and every other height on the street is measured off it. `THICK_WANDER` is
how much one stone has over the next, as a share.

**One wander and not two.** A stone's thickness and how proud it sits of its
neighbours are the same fact said twice: a thicker stone set in the same sand
stands higher. They were written as two constants on the same day and had
already drifted by the evening, which is the fault this repo keeps finding in
other clothes.

**And T turns the dial while you are standing on it.** Jake: *give me the
lever to play with while it's open, some key press to move between the levels
while I can watch.* `THICKS` is six rungs an eye can tell apart, 13, 20, 26,
34, 45 and 58 millimetres; T walks up and Shift with T walks down. The sixth
went on after he had walked the first five and said thicker looked better: a
ladder whose top rung is the answer was too short to ask the question.

**The street is laid at the sixth**, which is fifty eight millimetres. He
walked all six and said *i like it here*, and that is a stop and not a
ceiling: the sixth rung went on because he had run out of ladder, and this
time he had somewhere further to go and did not take it. So there is no
seventh. My own read before he walked it was that fifty eight was past the
turn and the answer would land at 34 or 45, and it did not.

The plate says which rung, in millimetres and as a count, so he can read what
to tell me rather than counting presses, and only while flying, since nobody
else can move it. Each press also says on stderr what it cut and how long the
bake took, which is what a play log keeps.

**Only while flying**, like R's door. This decides what the street should be
rather than being a thing the building does, and it stops for a second on
every press. A press and not a hold, too: the repeat rate is faster than the
bake, so held down it walks off the end of whatever you meant to stop at.

**A write over the pixels, not another texture.** The street's bump map is
about a third of what this room spends on memory, so a rung per press would
leave the old one uploaded each time. The engine's spec 0074 writes into an
id that is already drawing, and everything using it shows the new cut on the
next frame.

Proved by replay rather than by argument: two presses under `--play`, then
the frame compared against a build compiled at 45 millimetres. Nought pixels
apart, against 413,032 from the one it started at.

**`DEEP` is reckoned and not measured.** The bake squeezes the field into one
byte of the bump map's alpha and the draw says what that byte is worth in
metres, and those are the same question asked twice, so they are one constant
summed from the terms that make the field. Too small and the proudest crowns
clip flat; too large and the field uses a fraction of the channel the eye is
walking through. `village::tests::the_street_fits_the_depth_it_says_it_has`
holds both at every rung of the ladder, not only the one the street starts
on, since the key walks the whole of it while he is standing there. Each half
has a control that fails, and so do both halves of
`tests::t_cuts_the_street_thicker_and_shift_t_thinner`.

## Moss and lichen

Jake, 2026-12-13: *add some lichen and moss, as realistically as you can.*
Realistic is mostly about where they are not, so both are barred from the
polished lines the wheels run in outright. `worn_at` is one account of those
for the colour and for what grows, and `growth` is one account of the two
plants for the colour and for the bump, because moss written twice is moss
that comes apart the first time either half moves.

**Moss is a joint plant.** It roots in the grit between two stones and sits
in the bottom of the slot; it does not grow on an open face, because there
is nothing there to hold water. Where it is damp comes off two sizes of
patch and a high bar. A damp field made mostly of the distance to the kerb
gives a green stripe down both sides with every joint filled alike, which is
a lawn with stones in it; what a street has is three or four joints together
and then nothing for a yard. And it is dark: at the palette's own leaf value
the joints came out as piping.

**Lichen is a face plant, and one colony to a stone.** A crustose thallus is
a single organism spreading from where its spore landed, so it is round-ish
with a lobed rim, it stops at the joint, and a stone either carries one or it
does not. A lichen field scattered across the street instead gives a wash
that runs over joints as if the street were one rock, which is the tell.
Two kinds rather than one, the pale grey-green and the ochre, because one
lichen reads as a stain and two read as living. Thin, so the stone's own
grey shows through: painted solid, every colony is a sticker.

## Tests

- `village::tests::the_street_leans_at_its_joints_and_lies_flat_on_its_stones`
