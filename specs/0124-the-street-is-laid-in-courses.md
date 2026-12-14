# 0124 The street is laid in courses

**Status:** implemented
**Date:** 2026-11-21
**Built:** 2026-11-21, in four rounds, one of which was taken back out.

## Goal

Jake, with two photographs: the stones should arc in pattern like the first,
and the second is how the texture, depth and colouring should imitate. And
before that: make the cobble stone more impressive by adding depth, thickness,
mipmaps, with the lighting making the grooves between the stones deep.

## Behavior

**Courses, after two years of fans.** The street was laid in fans, which is
Segmentbogenpflaster and is a real way to lay a German street. It read as
algorithmic to Jake twice: first as bullseyes, when every fan's middle sat on
the centre line, and then, with the middles on a wandering grid, as the lines
where one fan meets the next. Those lines are real. Two fans a row apart
share the ground halfway between their middles, a grid of middles makes a
grid of halfway lines, and wander in a middle slides its line without bending
it. Looking down the street you saw five or six of them running to the end.

Then he sent three photographs of what he was after and not one of them was a
fan. All three are courses laid across the way the traffic runs, every stone
its own width, every course bowed a little off straight. So: `course` says
where the joint behind course `n` lies at a place across the street, bowed
and wandering; `joint_at` says where the joint before stone `m` of that
course lies, with the whole course shifted along by a share of a stone so no
two courses line their joints up. `sett_at` is still the one account of which
stone a spot belongs to and how far it is from that stone's own edge, so the
joint and the dome are the same question asked twice.

**The bow is taken off before the course is counted.** It shifts a stack of
courses by more than a stone at the ends of its swing, so a guess off the
pitch alone can be two courses out, and missing the right one makes `near`
jump from one texel to the next in the middle of a stone. The street's own
test read that as a stone leaning 80 out of 128 where three was the most the
dome was worth.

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
