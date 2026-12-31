# 0076 A neck and a collar

**Status:** implemented
**Date:** 2026-11-14

## What this is for

Spec 0075 made the torsos better and left the close-up alone, on the
grounds that what was left was taste. The mirrors are the only place in
this building you see a body at arm's length, and from there every figure
wore a pale disc on its shoulders with a thin tan peg standing in the
middle of it. Jake, 2026-11-14: the collar.

It was not taste. It was three sizes handed to the wrong thing.

## What the disc was

**The top of a lathe is a hole.** The torso's profile ended 0.21 across, so
the shoulders had a 0.21 opening in them, and what shows through an opening
in a single surface is the inside of its own far wall. That is the disc, and
it is lit face-on by whatever is above.

The neck was supposed to fill it, and could not, for three reasons found in
that order by rendering the same frame with one thing changed at a time.

**The neck was half the width it reads as.** It is drawn from the torso's own
mesh, and `NECK_WIDE`, which reads as a width and is `HEAD_WIDE * 0.58`, was
handed straight to `with_scale`. A scale multiplies what the lathe already
is, and the lathe is 0.45 across, so every neck in this building came out
0.052 rather than 0.116.

**And two thirds the height, starting above the shoulders.** The same
mistake in y: `NECK_TALL + 0.05` multiplied by a mesh already `TORSO_TALL`
tall gave 0.08 instead of 0.13, and the placement put its foot four
centimetres above the torso's top rather than inside it. The comment beside
it said it runs a little into both ends. It ran into neither.

**And its base was a point.** A neck made from the torso's mesh has the
torso's shape, and the torso closes to nothing at its foot, so the neck
tapered to a point and sat in the hole like a peg in a socket two sizes too
big.

## What it does

**The neck is its own mesh**, off the same lathe with a profile of its own:
a column, a little wider where it meets the shoulders, closed at both ends.
Its width and height are metres now, not scales.

**It runs `NECK_SUNK` into the shoulders and the same into the head**, so
there is no seam at either end, which is what the old comment claimed and
did not do.

**And the shoulders shut to 0.10**, which is under the neck's own base, so
there is no opening left to see through. The last of the profile is a slope
rather than the two-point step it was, because a step a fiftieth of the
torso's height deep is a horizontal ring pointing straight up at the
ceiling.

## What it does not do

- **No collar as a thing.** There is no band, no lapel and no change of
  colour at the neck. What there is now is a body with a hole in it mended.
- **The head is where it was.** `HEAD_FROM` is spec 0033's and this did not
  touch it.
- **A lathe is still a lathe.** See spec 0075's own last section.

## 2026-11-14: and the fix left the same trap behind

The neck's own profile went in normalised, taking its size from the scale
it was drawn with. Every other profile in that file is in metres:
`torso_profile` gives 0.45, `cloak_profile` gives `CLOAK_TALL`, and what
the drawing multiplies them by is how big this particular person is, a
number near one. One profile of a different kind is the next version of
the bug this spec is about, and it would have arrived the first time
somebody scaled the neck the way all the others are scaled: 1.18 metres
across.

It is in metres now, scaled by `thick` like the rest, and `NECK_LONG`
names the length so the mesh and the gap it spans cannot drift. Nothing
moved: every picture reference passed untouched, which is what says this
was a refactor and not a change.

**And the rule is held rather than written down.** `a_figure_is_not_nothing`
walks the profiles, so it gained the neck, the cloak and the helm, and it
now asks each of them to be a part of a body rather than a unit shape.

## Acceptance criteria

- A neck is wider than the hole it fills. — `people::tests::a_neck_fills_the_hole_in_the_shoulders`
- And it runs into the shoulders below and the head above. — `people::tests::a_neck_reaches_the_shoulders_and_the_head`
- The figure still draws close up. — `tests::the_figure_is_drawn_close`
- Every profile in the file is a part of a body, in metres. — `people::tests::a_figure_is_not_nothing`
- The belt sits where the body already has a waist. — `people::tests::the_belt_is_where_the_waist_is`
- Every band stands clear of the cloth it is on, which is the coplanar fault by
  construction otherwise. — `people::tests::every_band_stands_clear_of_the_cloth`
- The cuff is on the forearm, short of the hand. — `people::tests::the_cuff_stops_before_the_hand`
- A villager draws at two metres, where the garment is. — `tests::the_villager_is_drawn_close`
- The cloak is narrow at the throat and wide at the hem, all the way down.
  — `people::tests::the_cloak_hangs_wider_as_it_falls`
- It is over the shoulders on every build, not between them, at every
  height the cloth hangs over.
  — `people::tests::the_cloak_covers_the_shoulders`
- ~~It stops above the belt, so the body under it is still a body.~~
  **Struck by spec 0392**, which took it to the thigh. The reason here
  was right and the means were not: what keeps the body under a cloak
  readable is that the front stands open, which spec 0387 put in, and
  the hem was only ever standing in for that.
  — `people::tests::the_cloak_stands_open_on_the_body_it_covers`
- Its folds run down the cloth and close at the seam.
  — `people::tests::the_folds_run_down_the_cloak`
- Below the shoulder it falls within twelve degrees of plumb.
  — `people::tests::the_cloak_hangs_wider_as_it_falls`
- Its hem is not a level ring, and its throat is.
  — `people::tests::the_hem_is_not_a_level_ring`
- It is shut round the neck, so there is no looking down into it.
  — `people::tests::the_cloak_gathers_at_the_throat`
- It is open down the front, by a hand's breadth and not by a seam.
  — `people::tests::the_cloak_is_open_down_the_front`
- And it is pinned at the throat, so the opening is a V with a brooch at
  its point. — `people::tests::the_cloak_is_pinned_at_the_throat`
- A helm is a band, a dome and a nasal, and the nasal is a strip hanging
  off the band. — `people::tests::a_helm_is_a_band_and_a_dome_and_a_nasal`
- The cloth has two sides and a thickness between them.
  — `people::tests::the_cloth_has_two_sides`
- An einherjar draws at two and a half metres, where the cloak is.
  — `tests::the_einherjar_is_drawn_close`

### Verified by hand

- No pale disc on anybody's shoulders. — run the arcade, go into the hall of
  mirrors and stand at the glass.

## 2026-12-26: the garment gets its edges

Jake, on a clip: *the people look unnatural, for lots of reasons, but number
one is their shirts or tunics or whatever they're supposed to be.*

**There was no edge anywhere on it.** The coat is one colour over a smooth
lathe from the hem to the collar, and the sleeves are the same colour as the
body, so what a figure wore was a bell with a head on it. "Whatever they're
supposed to be" is the exact complaint: the garment is not a tunic or a coat
or a shirt, because nothing on it says which. A collar at the top was already
there and is drawn in the coat's own colour, so it was not an edge either.

Three bands now, all one mesh at three transforms:

- **A belt** at 0.40 of the torso, which is where `torso_profile` is already
  narrowest. Leather, with its own colour rather than the coat's darkened: a
  band at half the cloth's value reads as a crease, and a belt has to be a
  different material or it is a shadow.
- **A facing at the hem.** From behind at eight metres the cloth stopped on a
  level line with two thin legs under it, which is a bell. A finger's depth of
  the cloth turned back gives the bottom its own shadow.
- **A cuff** near the wrist. The whole arm is the coat's colour down to the
  hand, so an arm hanging against the body has no line of its own: in the clip
  the near figure had no arms at all until it moved one.

Every band stands a little proud of what it sits on, which is not a detail.
A band at exactly the width of its cloth is two exposed faces in one plane,
this building's oldest fault, and it is invisible while the two are the same
colour.

**The collar stays in the coat's own colour, and that was tried the other
way.** Dressed in the cloth turned back like the hem and the cuffs, it came
out as a notched grey band across both shoulders: an eighteen-sided cone
standing nearly edge-on to the eye has facets that read as teeth, and the only
thing that had been hiding them was the collar being the same grey as the
chest under it. Standing its foot proud of the torso changed nothing, which
ruled out the coplanar fault; drawing no collar at all took the teeth with it,
which named the cause. A neckline is worth having and this is not the way to
get one.

**And a picture that can see it.** The whole of this went in without moving
a single reference picture, which is the second time this spec has recorded
that about this body. The cook's own shot is 320 by 240 of a small dark
figure, and a band a finger deep does not reach its threshold. The same cook
at the same second from a third of the distance, at 700 by 1000, is
`tests::the_villager_is_drawn_close`.

**What is left and was not touched.** He said lots of reasons and named one.
The arms still hang inside the torso's silhouette from behind, the trousers
are close enough to some coats that the whole body below the neck is one dark
column, and there is nothing on the cloth: no fold, no crease, no seam.

## 2026-12-27: the wrong people were dressed

Jake, on the next clip: *these people look the same as before.*

**They did, and he was looking at a different set of people.** There are two
kinds of figure in this world. The village out in the field is `Look::Guest`,
which is the coat and the collar, and that is what the section above put a
belt, a hem and cuffs on. Everybody in Valhalla's steading is
`Look::Einherjar`, which is `carved`, and a carved figure wears a cloak over
the top of all of it. His clip was in the steading. The belt was there; it
was under the cloak.

**And the cloak was an inverted funnel.** It was 0.68 across at the throat,
where the neck is 0.116, narrowing to 0.47 at the hem. Widest where the body
is narrowest and narrowing as it falls, which is a lampshade. From behind it
read as a sandwich board hung on somebody, and it covered the figure from the
jaw to the hip, so the one thing on screen was a flat slab in one colour.
That is "their shirts or tunics or whatever they're supposed to be", a second
time and on the garment that actually fills the frame.

So:

- **It hangs.** 0.16 at the throat and 0.74 at the hem, which is the way
  cloth falls off a shoulder. The swell out of the throat is a power below
  one, because a shoulder is not a slope: a straight cone from the throat
  reaches only 0.38 by the time it is down at the shoulder joint, twelve
  centimetres below, and the arms come out through the top of it. That
  clearance is held over four hundred builds, because the cloak takes `girth`
  and the arms take `wide` and `STOUTER` is what sets those two apart.
- **The folds run down it.** The old ones were a ripple in the profile, and
  a profile is a function of height alone, so every fold was a hoop round the
  cloak and the only thing they changed was the taper. The comment over them
  said they were there so it was not a traffic cone. A cone with rings on it
  is still a cone. The fold is a function of the angle now, deepest at the
  hem where the cloth has the most slack and gone at the throat where it is
  gathered, which is what scallops the hem.
- **It is a mesh of its own and not `cellar::turned`.** A lathe gives a
  circular section and this one is not circular. It needs more sides than
  `CUT_SIDES` for the folds to show, and the cuts a carved thing is meant to
  show are the eight fold crests now, which are deeper than nine regular
  facets ever were.
- **It stops above the belt.** At the chest rather than the hip, so the belt,
  the hem and the cuffs from the section above are all on screen under it.
- **And it is shut round the neck**, which is this spec's own fault one
  garment out. At 0.30 across over a neck of 0.116 the throat was a hole, and
  from anywhere above the shoulder line you looked down into the cloak and saw
  the lit inside of its own far wall: a pale horseshoe standing round the
  neck, which is the same pale disc spec 0076 is named for. Gathered onto the
  neck it is shut, and the swell that has to clear the shoulders starts from
  there.
- **And it has a facing at the hem**, which is the same argument as the belt
  and the hem one garment over. At the throat first, and that was wrong: the
  swell out of the throat is steep by design, so three centimetres below it
  the cloth is already 0.50 across against 0.16 at the neck, and a band there
  came out as a pale yoke over both shoulders. A straight cylinder cannot sit
  on a cone that is turning that fast. At the hem the cloth changes by a
  centimetre over the same three. The facing carries the folds, because a
  plain ring under a scalloped hem stands out at every trough and vanishes at
  every crest.

**And a picture that can see it.** Three changes to this body in a row went
in without moving a reference picture, and this one would have been the
fourth: `steading` has these figures in it and does not see a garment on
them, and the cook's close shot is the village, which wears the coat and not
the cloak. `tests::the_einherjar_is_drawn_close` is one of the steading's
own at two and a half metres, pinned to a second and to a figure rather than
to a landmark, since what it is for is what somebody is wearing.

**What is left and was not touched.** The grey column that crosses the near
figure in his clip is its own forward-swung leg, a metre from the lens: it is
straight, which is correct at that point in a stride, and it has no knee
break or ankle to say which end is which, so at that distance it reads as a
log. Nothing above fixes that. The cloak is still closed all the way round,
because it is still a lathe, so it cannot be open down the front and there is
no brooch. And the helm is a plain grey cap with a bar beside the face that
reads as an ear flap from behind.

## 2026-12-27: and then it was an umbrella

Jake, on the clip after that: *they look like they're wearing umbrellas.*

**A power curve is a canopy.** One power from the throat to the hem swells
hardest at the top and flattens toward the bottom, which is the shape a
parasol opens into: the cloth left the neck steeply and then ran out almost
level, and the hem stood out in the air on a rim ten centimetres clear of the
body all the way round. Everything the section above says about hanging
rather than flaring was true of the first half of the fall and false of the
second.

Cloth does the opposite. It goes out fast to clear the shoulder and then
hangs, within a few degrees of plumb the rest of the way. So the shape is a
table of rows now, `CLOAK_SHAPE`, like `torso_profile`'s: a gather at the
throat, a fast swell to the shoulder, and then three rows that give back two
centimetres over the whole of the rest of the fall.
`the_cloak_hangs_wider_as_it_falls` measures the angle off plumb from the
shoulder down and holds it under twelve degrees, which is the one number
that says canopy or cloth.

**And the hem is not level.** An umbrella's edge is cut round and ends on one
height the whole way round, and so did this: the folds scalloped the outline
seen from the side and the bottom was still a flat ring. Cloth gathered into
folds has more of itself in a crest than in a trough, so the crests hang
lower and the hem goes up and down round the figure. The facing carries the
same wave, for the same reason it carries the same folds.

The throat does not wave, because it is gathered onto the neck and a wave
there is a gap.

**What this did not do.** The cloth over the shoulders is still a surface of
revolution squashed front to back, so it is a smooth dome from the neck
rather than cloth lying on two shoulders with a hollow between them. The
mesh is a free surface now and could have that, and a shoulder line would be
the next thing worth trying if the figures still read wrong. The cloak is
still closed all the way round.

## 2026-12-27: and then it was still not a top

Jake, on the third go: *they still read wrong. very stiff, the shape is
barely readable as a top someone would wear.*

**A closed shell is never a garment, and all three builds were one.** The
lampshade, the umbrella and the one after it were each a better cone than the
last, and a cone has no way in and no way out. Nothing about it says which
way it faces or how somebody got into it. What reads as clothing is the
edges, where the body goes in and comes out.

So the cloak is open down the front, forty-eight degrees of it, fastened at
the throat with the tunic and the belt showing between the two edges. It is
not a surface of revolution any more and cannot be mistaken for one.

**And the cloth has a thickness.** Thirteen millimetres, which is a heavy
wool. A sheet with no thickness is one-sided, so the far half of an open
cloak is invisible from in front and the hem is a mathematical line rather
than a cut. The section the cloth makes is a closed loop now: out along the
face, across the cut at one front edge, home along the lining, and across the
cut it started at. That cut is the edge the hem facing used to be drawn for,
so the facing is gone and its mesh with it.

**Two things were tried on the way and are not in.** Faceting the cloth, so
every triangle took its own normal, turned the folds into pleats with edges
and the rest of it into flat panels: the whole thing came out as folded card,
stiffer than the smooth one it was meant to fix. What says cloth is the
outline and the creases, not the shading. And the first build of the opening
put it down the figure's back, because the mesh's own x is the walker's right
and the frame is right handed with y up, so plus z is behind somebody. The
tell was one picture with the helm's nose bar peeping round the side of the
face and the tunic showing between the two front edges, which cannot both be
the front.

**What is in besides.** The section is squared where it lies on the
shoulders and round by the hem, because an ellipse has no shoulder anywhere
in it and cloth over somebody is a flat panel front and back with a corner
where it goes over. And the folds are no longer an even rosette: eight of one
depth at one spacing is a pie crust, so a slower crease of three is laid over
them, which closes at the seam and lines up with eight only once the whole
way round.

## 2026-12-27: a top twice the width of the shoulders

Jake, off a clip: *nobody wears a top that is nearly twice the width of
their own shoulders, it looks ridiculous.*

He is reading the ratio right. The cloth was 0.70 across at the hem and
0.787 at the crest of a fold, which is 5.05 head-widths, over arms
spanning 0.455 at the shoulder, which is 2.92. A person's shoulders are
about three heads and a cape over them about three and a half.

**A third of the excess was a test written to the worst case
anywhere.** `the_cloak_covers_the_shoulders` asked the cloth at the
shoulder line to clear the arm at its thickest point, which is ten
centimetres lower, at the middle of the upper arm. The cloth there is
wider than the cloth being measured, so the garment was cut to a bulge
that sits under a different part of it. It asks at every height now,
walking the same `arm_at` the arm tests use, and the hem comes in from
0.70 to 0.65.

**The rest of the excess is not the garment's.** What the cloth has to
clear is the upper arm at 0.521 across, and the arm is where it is
because the torso is 0.45 at the shoulder: an arm any further in
disappears inside the body, which is the fault of the morning. 0.45 is
2.9 heads, which is a whole person's shoulder width being spent on the
chest alone, and then the arms hang outside that and the cloth outside
them. The chain is torso, arms, cloth, and the first link is the one
with the slack in it.

Asked, Jake took it the same day: *yes, narrow the chest.* Spec 0335
has the body. With the chest at 0.36 and the arm in to 0.172, the same
rule gives this cloth 0.60 at the hem and 0.674 at the crest of a
fold, which is 4.3 head-widths against the 5.05 it started at. The
number has never been picked; it is read off the arm under it, and
every centimetre it lost was the body's.

**And below the shoulder the cloth now hangs plumb.** The hem used to
be wider than the chest, on the rule that cloth falls away as it goes
down. It does, over a shoulder; below the shoulder there is nothing
left to clear and every millimetre of flare is paid for in silhouette.

## 2026-12-27: the brooch and the band

The last two things the section above left standing, taken together
because they are one fault twice: a garment and a helm that each had
the right outline and nothing on them.

**The cloak's top edge cut straight across the collarbone.** The
opening was one angle, `CLOAK_GAP`, from hem to throat, so the two
front edges ran parallel all the way up and stopped level with the
shoulders. A cloak does not open like that. It is held at the throat
by one thing and everything below the pin opens because of it, which
is a V and not a slot. `people::cloak_gap` runs the angle from 0.42
at the hem to 0.055 at the throat, and `people::brooch_profile` is
the boss that holds it: a round brooch 54 millimetres across standing
17 proud of the cloth, over the seam the two edges leave. Not nought
at the throat, because two cut faces in one plane is the fault this
building keeps finding.

**The helm's band was there and was invisible.** `helm_profile`
stepped out six per cent for the bottom sixth of the dome, in the
helm's own colour, so what it drew was a step in one grey surface.
A band is a band because it is another metal. It is its own ring now,
`people::helm_band_profile`, drawn brass, and the dome above it is a
plain dome again.

**And the nasal was a block.** 69 millimetres long against 55 wide
and 35 thick on a head 0.23 tall: as square as it is long, landing
beside the face rather than down it, which is the ear flap Jake read
from behind. 92 long, 42 wide, 20 thick now, and brass like the band.
That last part is what actually stopped it reading as a flap: a grey
bar hanging off a brass rim is two things, and one piece of brass
going round the brow and down the front is a helm.

The brooch is steel rather than brass, because brass on the olive
cloak was the cloak.

