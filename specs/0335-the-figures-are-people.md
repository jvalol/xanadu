# 0335 The figures are people

**Status:** implemented
**Date:** 2026-12-21

## Goal

Get the figures in this building past the uncanny step they have been
stuck on since they were first drawn: from a doll with a human outline
to somebody you would not look at twice.

## What Jake asked for

2026-12-21, at a mirror: *the humanoid figures need a lot of work. they
look like animatronic dolls with odd shapes to their parts. their faces
don't land, it feels like the weakest part of all this at the moment.*

Then, with the whole list: *the shoulders are unnatural, the neck,
there's no hair or facial features including beard or mustaches, not
women that i can tell, very little variety between each of them. let's
chip away at making them look more human and less robotic doll.*

And: *there are people in valhalla who are not me, and i may want to put
people elsewhere too.*

## Why one spec and not five

Because there is one body. Valhalla's einherjar, the village's
labourers and the figure of you in the mirrors are the same meshes out
of `people.rs` wearing different clothes, so every change here lands in
all three rooms at once and a change that only suits one of them is the
wrong change. That is also why this is chipped rather than rebuilt: the
same body carries every room, and the way to find out whether a chip
worked is to look at it in the mirrors, where you can get close enough
to see.

## The odd shapes, and what each one was

Four of them, each a number rather than a modelling problem.

**A hand was a ball.** It was the head's own egg at `Vec3::splat`, so a
hand was a sphere 0.085 across on the end of a thin sleeve, with the
seam showing. A hand is about twice as long as it is wide and a third
as thick as it is wide, and at any range you can see one of these at,
that is the whole of what reads. No fingers, which is the same argument
spec 0033 makes about the face, one size down.

**A shoulder was a ball too, and this one had a number behind it.** The
torso goes widest at 0.45 across exactly where the arms hang, and an arm
is 0.055 of radius, so at `ARMS_APART` of 0.245 each arm's outer edge
stood 0.075 past the widest part of the body. That is not a shoulder; it
is a pauldron. The 0.245 was set on 2026-11-09 against a torso that went
widest *under* the armpit, where standing the arm out was the right
answer. Spec 0075 reshaped that torso the same week and the arm spacing
was never brought back in with it: a number tuned against a shape that
no longer exists.

At 0.195 the arm stands 0.025 proud, which is what a deltoid does, and
the hand at the bottom of it comes down just outside the hip rather than
a hand's width out in the air.

**A coat tapered to its hem.** It ended at 0.30 across while the legs
stand 0.10 either side of the middle and are 0.18 of their own, so the
legs came out past the coat on both sides and what was left of it
between them hung down as a wedge. A coat flares to the hem. At 0.42 it
covers the tops of the legs and reads as a coat over trousers.

**The arms hung below the knee**, and the file said so itself. The note
on `TALL` from 2026-11-08 sets the target out loud: a hand hangs at 0.39
of the height, and at 0.51 the arms were a quarter short and ended at
the hip. `ARM_TALL` went to 0.74 and the fingertips landed at 0.249.
That is the other end of the same fault, and it stood for six weeks
because the correction was never measured. Jake, 2026-12-21: *there
have to be sources you can reference for the shape of a person.*

The shoulder is at 1.346, a hand is 0.175, and 0.39 of 1.73 is 0.675,
so `ARM_TALL` is 0.496. Nothing about it is a matter of taste.

**And the hem came back in with them.** At 0.42 the coat reaches 0.21
either side and an arm hangs at 0.195, so once the wrist rose above the
hem the hand came down inside the coat and read as a stump. 0.38 covers
the tops of the legs, which stand out to 0.19, and leaves the arm's own
line outside it.

**Nobody had any hair.** Which is the largest of the four, because hair
is a silhouette and a colour at once: it fixes the back of a head, it
gives the crowd its first axis of variety, and it is the thing that was
making a bald even-coloured egg read as a mannequin's head.

## How hair is cut

A cap off the skull's own curve. `people::hair_profile` reads
`head_profile` at the same height and grows it by `HAIR_PROUD`, so the
hair is the head's shape and cannot be any other shape, and
`HAIR_LIFT` stands it clear of the scalp rather than letting the two be
the same surface twice over.

**Tipped back by `HAIR_TIPS`.** A lathe's rim is level and a hairline is
not. Flat on, the first one was a bathing cap: the same height at the
brow, the ear and the nape, so from the front it was a line ruled across
the forehead and from behind most of the back of the head was bare under
it. One rotation buys the rest.

**Six colours, off a different slice of the seed.** The coat, the
trousers, the skin and the brows all come off `seed % 4`, which is why
there are four people in this building and the fifth is the first one
again. Hair taken off the same remainder would have changed nothing:
coat 2 would always come with hair 2. `people::hair` takes `seed / 3`
instead, so the two cross and four coats give twenty-four people.

**And one in seven has none**, which is variety that costs nothing. Not
`seed % 7 == 0`: the figure of you in the mirrors is seed 0, like
everybody's first, and that rule makes the single head in this building
anybody ever walks up to and studies the one that is bald for ever. It
is `== 3`.

### And one thing downstream of it

The well's own test asked whether a pail set down 0.52 from the feet was
within reach, and measured that against `ARM_TALL`. The two only ever
agreed because the arm was long enough to cover the hand as well; cut to
0.496 the pail went out of reach without moving. How long an arm is and
how far somebody can reach are two questions, so `people::ARM_REACH` is
its own number now and the test asks that instead.

## The neck, 2026-12-22

All eight centimetres of it showed, in skin, from the jaw down to a flat
shoulder line, so the head sat on a peg. Dressed to `COLLAR_TALL`, three
of those are collar and the rest is a neck.

**Its foot stands at 0.965 of the torso and not at the top.** The torso
shuts from 0.26 to 0.10 over its last fiftieth, which is spec 0076's fix
for letting the neck through without leaving a rim to see, so a collar
standing on 1.00 would stand on nothing and overhang the shoulder on
every side.

**And its rim is sized front to back, not across.** The collar is drawn
on the torso's own section, which is `TORSO_DEEP` as deep as it is wide,
and the neck inside it is round. A rim set by eye to clear the neck at
the sides is narrower than the neck front and back and the throat comes
through it: at 1.10 the test reports the collar 0.1266 through a neck of
0.1305. `COLLAR_CLEARS` is 1.62 for that reason and not for how it
looks.

**Not on the carved ones.** Valhalla's cloak already comes up round the
throat and would have this inside it.

## The head, 2026-12-22

It was 0.85 as wide as it is tall. A head is 0.66, and 0.85 is the
number for how deep it is.

**One number was answering two questions**, which is the fault under
most of the ones in this spec. The lathe gives a circular section, so
`HEAD_WIDE` was both the width and the depth, and 0.2 was a reasonable
depth and an egg of a width. `HEAD_DEEP` is 1.29 now and the head is
0.152 across, 0.196 through and 0.23 from the chin to the crown, which
is a skull.

**And everything measured off it had to say which it meant.**
`EYE_APART` is across; `EYE_OUT` is through, and so are the brows' sink
and the nose bar's stand-off, both of which were depths taken off a
width. Left alone, the eyes end up 0.0811 forward of the axis inside a
skull that reaches 0.0981, which is a figure showing you the back of its
head. The test says so in those words.

**The eyes did not move.** `EYE_APART` and the rest grew from 0.16 to
0.205 of the head and so on, which is the same distance in metres off a
narrower head. That lands them where a face has them without anybody
choosing it: 0.064 between the pupils against a face 0.152 wide is 0.42
of it. On the round head the same eyes were 0.32 of it and read as set
close together.

**And so did the neck.** `NECK_WIDE` went 0.58 to 0.744 of the head,
which is 0.116 either way. A neck does not get thinner because a skull
stopped being round.

## The face, 2026-12-22

A nose, a mouth, and whiskers on some of them. And the brows and the
eyes moved, because putting a nose between them showed what was wrong
with both.

**A flat thing on a round head is a chord, not a tangent.** This is the
whole section. An eye, a brow, a lip and a moustache are all bars laid
across a curved face, and there are only three places to put one: at
the depth of the middle of the face, where both ends stand off the
cheek; at the depth of its own outer end, where everything inboard of
that is inside the head; or along the chord between its two ends, where
it is within a few millimetres of the face the whole way. The brows
were doing the second of those, fifteen millimetres deep at the inner
end, so what Jake had been looking at was a dash at each temple. The
eyes were doing the first and standing a centimetre off the cheek.
`people::laid_across` is the third, and everything flat on the face now
goes through it.

**The chin that shows is not the bottom of the head.** The first nose
was laid out on the canon's thirds taken from nought, which drew a slab
from the brows to the throat. The lathe's section is circular and a
neck is 0.116 across, so the bottom fifth of the head is a cone inside
the neck's cylinder and is never drawn at all. `CHIN_AT` is where the
head comes out of the neck, and the nose, the mouth and the whiskers
are laid out from there. A real jaw is narrower than a real neck, so
this is a fact about heads rather than a fault to fix.

**The nose is turned and not boxed.** The box version was a flat lit
panel the width of the face's middle third, which is a visor: the same
answer this head had already given once over the brows. A turned form
takes the light across itself the way a nose does and needs no shading
of its own. It is widest at the nostrils, rounded off under them, and
closes to nothing at the root between the eyes. Its axis runs from the
face at the root to `NOSE_PROUD` clear of the cheek at the base, and
the lean is worked out from those two depths rather than written down
beside them.

**A beard is the skull again, the way the hair is.** The guess in this
spec's own list was that beards would want to be colour on the lower
face rather than geometry, and on a lathe those are the same thing: the
hair is a second skull a little bigger than the first, taken over the
top, and a beard is that taken over the bottom. Tipping it forward was
tried and does not work. The rim swings on an arc about the chin, so
the front of it climbs to the nose and goes four centimetres inside the
head on the way. Level, the band it leaves round the back of the jaw is
the bottom fifth of the skull, which is where a beard does in fact
wrap to.

**Whiskers are the third slice of the seed.** The coat, the trousers,
the skin and the brows all come off `seed % 4` and the hair off
`seed / 3`; a remainder on five crosses with both. Not seven, which is
what decides baldness: on seven, every bald man in the building would
have had the same chin. One in five is bearded and one in five has a
moustache, and the colour is whatever the hair is whether or not there
is any, so a bald man's beard is still his own.

**Seed 0 is clean shaven**, which is the same argument as not making
him the bald one. That is the figure in the mirrors and the one head
anybody walks up to and studies, and whether Jake has a beard is not
something this file knows.

## Variety, 2026-12-22

The last of what Jake named on 2026-12-21: *very little variety between
each of them.* Four faults, and only the last is a palette.

**Four lists came off one remainder.** The coat, the trousers, the skin
and the brows were all `shade % 4`, so the building held four people and
the fifth wore the first one's whole kit. `people::worn` hashes the seed
with the slot, so a green coat says nothing about the trousers under it.
The rates stay remainders, because how often somebody is bald or bearded
is a share and `seed % 7` says a seventh in a way no hash does.

**The lists were short and all one lightness.** Seven coats, six
trousers and eight skins now, and the coats run 0.085 to 0.35 where they
ran 0.125 to 0.235. Hue is gone at forty metres and lightness is not, so
a pale coat and a near black one in the same street are what lets you
count the people in it.

**`BROWS` is deleted.** A brow is hair: it takes the hair's colour, the
way the beard already did. Two lists of one thing drift, and this was
one of them waiting to happen.

**One cap was the last thing in one size.** Three cuts, each a hairline
and a tip: a high one, the usual, and a low one that hangs behind as
well. The tip is what makes a low hairline possible, since a lathe's rim
is level and 0.52 flat is a fringe over the eyes. The hank behind is the
head's own egg squashed and set back past the skull, because a lathe is
the same all the way round and hair down the back is not.

The cap's rim also eases onto the scalp over its first eighth rather
than starting full width. Two millimetres proud from the first ring is a
step all the way round the head, which is the brim of a cap and read as
one.

**And a build was one number, which is a zoom.** `wide` scaled the arms,
the legs, the chest and the head together, so the crowd was one figure
at different distances. The chest takes `girth` now, which is `wide`
plus its own roll: 0.22 either way against the limbs' 0.11, added rather
than rolled alone so a barrel chest does not arrive on twig arms. The
head stays on `wide`, because head breadth is what varies least on a
grown person and an oversized head is the doll this spec opened with.

Stature is untouched at 0.075 either way. Widening it is the part of
variety that would read as a second build, which is parked.

## What the canon is, and what it is not for

The body has been on Richer's 7.5-head figure since November and most of
it holds: 7.52 heads tall, shoulders 1.96 heads across, hips 1.52, the
foot 1.04 heads long, a hand 0.76 of a head. What went wrong with the
arms was not the absence of a canon but nobody checking the fix against
the one already written down, which is why the arm now has a test rather
than a comment.

What a drawing canon cannot give is spread, and spread is what variety
is: it describes one idealised figure and says nothing about how far
either way real people go. For that the source is **ANSUR II**: 93
measurements on 6,068 US Army personnel, released publicly in 2017 as
two CSVs, with the 3D scans withheld. It gives shoulder breadth, hip
breadth and stature at every percentile, so a build spread stops being
a hand either way and becomes the actual 5th to 95th.

Its licence has not been read yet. The measurements would be numbers in
a comment rather than a file in the repo, but that is still a question
to answer before leaning on it.

## The dark column, 2026-12-27

Jake, after three rounds on the garment: *the trousers are close
enough to some coats that the whole body below the neck is one dark
column.*

**Two lists each spread by lightness are not a person spread by it.**
The 2026-12-22 work above gave the coats a range from 0.084 to 0.333
so a street would not read as a uniform, and it did that job. The
trousers ran 0.098 to 0.217, which is wholly inside the coats' range,
and the two were picked independently. So about half the pairings put
a coat within a tenth of a stop of the trousers under it and the waist
became the one place on a body with no line across it.

**Pairing them was the obvious fix and it was not enough.** Picking
the trousers against the coat rather than on their own, at half a stop
apart, moved a villager's legs from 47 to 54 out of 255. That looked
like nothing, and measuring the coat says why: the same coat reads 59
at the shoulder and 35 at the hem. A step smaller than a garment's own
shading is read as more of that garment, so the number to beat was
never the coat's colour, it was the coat's range.

So both halves. `aim::TROUSERS` is respread to 0.040 through 0.258,
three dirty pairs well under every coat and two of undyed wool well
over, with one in the middle. And `people::worn_apart` picks against
the coat at `people::APART`, seven tenths, which every coat can now
clear on one side or the other. The villager's legs read 67 against a
coat that tops out at 59.

**Picking the furthest each time would pass both tests and give seven
kits for seven coats**, so `worn_apart` gathers every cloth that
clears the step and lets the seed choose among those. That is what
`the_trousers_are_still_a_crowd` holds, and it is the test that fails
if anybody simplifies this to a max.

**Lightness and not colour distance.** A rule on how far apart two
colours are would let a teal coat over tan trousers through on the
strength of the hue, and `aim::COATS` says in its own note why that is
the wrong bar: at forty metres hue is gone and lightness is not. A
body reading as one column is something you see from across a yard.

## No arms from behind, 2026-12-27

Jake, carried from the first round and still true: *the arms hang
inside the torso's silhouette from behind*, so a figure standing still
has none until it moves one.

**Across was never the fault.** The arm does stand two and a half
centimetres proud of the coat at the shoulder and five or six further
down, and that looked like enough to rule out. What settled it was
painting the arms magenta and shooting a walking villager from
directly behind: two thin crescents hugging the silhouette, with the
coat drawn over everything else. The torso is `TORSO_DEEP` as deep as
it is wide, so its section is an ellipse, and at the arm's own
distance from the middle the coat still reaches 6.2 centimetres back
against the arm's 5.4. The arm was inside the body, not beside it.

**So the shoulder sits behind the chest, which is where a shoulder
joint is.** Four centimetres, about a quarter of the torso's depth up
there. From behind the whole cylinder now stands clear of the back,
and from in front the chest is in front of it, which is also what a
person looks like.

**And the arm hangs six and a half degrees out of plumb**, so the
shoulder keeps the contact `an_arm_hangs_against_the_body` holds it to
and the forearm clears the waist. Plumb, the limb lay flush along the
coat the whole way down with nothing between the two. What separates
an arm from a body is daylight, which is the background and is as
different from the cloth as anything in the frame can be.

**Both off the girth, and this is what the tests found.** `STOUTER`
exists so a broad chest is not a zoom, and the shoulders were placed
by `wide` while the body was scaled by `girth`: on the stoutest builds
the arm ended up back inside the coat, which is the fault being fixed.
Where a shoulder sits is a fact about the chest it hangs off, so both
numbers take `girth`. The arm's own thickness stays on `wide`, since a
broad chest is not a thick arm.

**What is not changed, and is the next lever if he wants one.** The
torso is 0.45 at its widest, which the file's own note on `TORSO_DEEP`
puts beside a real chest of 0.32: 0.45 is about what a person measures
across including their arms, and this body then hangs arms outside it.
Narrowing it to 0.40 doubles the sliver of arm that shows and was
rendered beside this one. It is not taken, because that number is
Jake's own pick from four shapes he was shown on 2026-11-09 and the
note beside it says so.

## The lean went the wrong way, 2026-12-27

Jake, on a clip the same hour the section above was written: *the arms
go through the torso and thighs.*

**Out of plumb was tipping every arm across its own chest.** A
right-handed turn about the way somebody faces carries their right arm
inward, not outward, so the six and a half degrees meant to open
daylight at the wrist closed it instead: the shoulder at 0.195 of the
middle, the elbow at 0.165 and the wrist at 0.142, against a coat hem
reaching 0.19 and a thigh reaching 0.153. The hand is 0.085 across, so
half of it was inside the trousers. One sign.

**And three tests held the wrong answer in place.** The clearances
here were all written as a second account of where an arm is — the
same trigonometry, by hand, in the test — and that copy took its sign
from the sentence in the doc comment rather than from the rotation in
the code. So the tests agreed with the prose, the prose agreed with
the intent, and the only thing that disagreed was the building. A test
that models the thing it is testing tests the model.

So there is one answer now. `people::arm_turn` is the whole rotation,
the draw calls it, and the tests call it rather than deriving it
again; `arm_at` places real points along the bones it returns. With
the sign the other way round, four of the six arm tests fail, where
before the fix only the two newest did.

**The one line that would have caught it** asks nothing about the
coat, the depth or the waist. It asks whether the wrist is further
from the middle than the shoulder it hangs from, which is what "out of
plumb" means and is the first thing that stopped being true.

## The chest, 2026-12-27

Jake, asked whether to narrow it: *yes, narrow the chest.*

The torso was 0.45 across where the arms hang. The head is 0.156, so
that is 2.9 head-widths, and 2.9 heads is a whole person's shoulder
width. It was being spent on the chest alone, and then the arms hung
outside it and the mantle outside them, which is how the cloth came to
be 5.05 heads across and read as a top twice the width of the
shoulders. A chest is 0.32 to 0.36 on a person; what makes up the
shoulders is the arms.

So the chest is 0.36, and the arms are what the shoulder width is made
of: 0.172 off the middle, reaching 0.205, which leaves 2.3 centimetres
of each shoulder outside the body where there used to be 3
millimetres. The mantle, whose width is read off the arm under it and
never picked, falls out at 0.60.

**Three things came in behind it, each because it was the next thing
in the way.** Narrowing the chest alone moves nothing below it, and the
arm cannot follow the chest in while it still has to clear the coat's
hem at the hip. So the hem came in from 0.38 to 0.35; it has to cover
the tops of the legs or it is a wedge hanging between them, so the legs
came in from 0.10 to 0.094; and two thighs 0.175 across at 0.094 apart
meet in the middle, so a thigh is 0.158, which is 15.8 centimetres on a
body 1.73 tall and is about what a person measures. The waist went
0.35 to 0.29 to keep a waist under a narrower chest.

**And a test that holds the arm from the other side.**
`an_arm_hangs_against_the_body` caps how far out a shoulder may sit, so
that it touches. Nothing capped it the other way, which is why an arm
with three millimetres of itself outside the body passed everything
here for a year. `a_shoulder_stands_proud_of_the_chest` asks for a
centimetre and a half.

## Acceptance criteria

- Every coat has trousers that stand at least `people::APART` off it
  in lightness. —
  `people::tests::every_coat_has_trousers_to_stand_against`
- Nobody wears trousers within that of their own coat. —
  `people::tests::nobody_wears_trousers_the_lightness_of_their_coat`
- And the step does not collapse the crowd into one kit per coat. —
  `people::tests::the_trousers_are_still_a_crowd`
- An arm stands further back than the coat behind it, all the way
  down. — `people::tests::an_arm_hangs_behind_the_chest`
- And there is daylight between the two below the elbow. —
  `people::tests::an_arm_clears_the_waist_below_the_elbow`
- An arm leans away from the body rather than across it. —
  `people::tests::an_arm_leans_away_from_the_body`
- And the hand it ends in hangs clear of the thigh. —
  `people::tests::a_hand_hangs_clear_of_the_thigh`
- A shoulder stands a centimetre and a half proud of the chest. —
  `people::tests::a_shoulder_stands_proud_of_the_chest`
- The fingertips hang at 0.39 of the height. —
  `people::tests::a_hand_hangs_where_the_canon_puts_it`
- A head is 0.66 of its height across and 0.85 through. —
  `people::tests::a_head_is_not_round`
- The eyes stand proud of the cheek they are set in, not of the middle
  of the face. —
  `people::tests::the_eyes_sit_proud_of_the_cheek_they_are_set_in`
- And they sit 0.42 of the face apart. —
  `people::tests::the_pupils_sit_where_a_face_has_them`
- The collar covers the join and leaves some neck showing. —
  `people::tests::the_collar_dresses_the_bottom_of_the_neck_and_not_all_of_it`
- Its rim clears the neck front and back as well as across. —
  `people::tests::the_collar_clears_the_neck_front_and_back_as_well_as_across`
- Hair crosses with the coat rather than following it, and one in seven
  has none. — `people::tests::hair_crosses_with_the_coat_rather_than_following_it`
- The figure of you is not the bald one. —
  `people::tests::the_figure_of_you_is_not_the_bald_one`
- A cap stands on the skull rather than in it, all the way round. —
  `people::tests::the_hair_sits_outside_the_head_all_the_way_round`
- The chin that shows is where the head comes out of the neck. —
  `people::tests::the_chin_that_shows_is_where_the_head_comes_out_of_the_neck`
- The nose, the mouth and the root of the nose sit where the canon puts
  them, measured from that chin. —
  `people::tests::the_face_is_laid_out_on_the_part_of_the_head_that_shows`
- A brow shows along its whole length rather than at its outer end. —
  `people::tests::a_brow_shows_along_its_whole_length`
- The nose reaches past the brow above it. —
  `people::tests::the_nose_stands_clear_of_the_brow_above_it`
- ~~And the back of it stays inside the head.~~ Struck by spec 0388: a
  nose welded into the skull has no back, which is what the weld is for.
- The mouth, the moustache and the base of the nose each have skin
  between them. —
  `people::tests::nothing_on_the_lower_face_lands_on_anything_else`
- A beard takes in the mouth and stops under the nose. —
  `people::tests::a_beard_takes_in_the_mouth_and_stops_under_the_nose`
- And sits outside the jaw it grows on. —
  `people::tests::the_beard_sits_outside_the_jaw_it_grows_on`
- The figure of you is clean shaven. —
  `people::tests::the_figure_of_you_is_clean_shaven`
- Whiskers cross with the hair rather than following it. —
  `people::tests::whiskers_cross_with_the_hair_rather_than_following_it`
- A hundred people are not four people. —
  `people::tests::a_hundred_people_are_not_four_people`
- Every colour in every list is worn by somebody in a crowd. —
  `people::tests::every_colour_in_every_list_turns_up_in_a_crowd`
- No coat is the colour of any trousers or any skin, and no list holds
  one colour twice. —
  `people::tests::nobody_is_one_colour_from_crown_to_toe`
- No cut hangs its hairline over the eyes once it is tipped. —
  `people::tests::no_cut_hangs_its_hairline_over_the_eyes`
- The hank behind the long cut clears the skull and reaches the neck. —
  `people::tests::the_fall_hangs_behind_the_head_and_not_in_it`
- A build is a chest and a frame rather than a zoom. —
  `people::tests::a_build_is_a_chest_and_a_frame_and_not_a_zoom`

### Verified by hand

- The shoulders slope rather than carrying a ball apiece, the hands hang
  as hands, and the coat ends over the hips. — stand in the mirror
  corridor:
  `--pose "-14.875,0.00,0.65,1.55,-90.0,0.0,113.3" --picture-for 1.5 --record /tmp/xanadu.play`
- The crowd no longer repeats every four. — `--go village`, and look up
  the street.
- The waist is a line and not a shade, close to. —
  `tests::the_villager_is_drawn_close`
- The face reads as a face at arm's length: a nose between the brows, a
  mouth under it, and no bar poking off the side of the skull. — stand
  at the glass:
  `--pose "-16.64,0.00,0.65,1.55,-90.0,-15.08,113.3" --picture-for 1.5 --record /tmp/xanadu.play`

## What is left

Nothing, bar what is parked below. The list this section carried from
2026-12-21 is done: the arms, the neck, the head, the face, the hair and
the variety.

## Parked

**A second build for women**, which was the biggest item on the list
above until Jake struck it on 2026-12-22: *let's hold off on genders.
too problematic at a proof of concept level.* It stays written down
because the reason it was on the list has not gone away. One body with
a spread of about a hand is still most of why the crowd reads the same,
and the answer to that is now the build spread on its own rather than a
second build.

Nothing in `people.rs` assumes one or the other. `built` returns a
height and a width off a hash of the seed, and the wardrobe is four
coats; widening either is the parked work's first half and is not
parked.

**And this parks a second build and nothing else.** Jake, the same
day: *things like long hair aren't off the table just because i said
let's avoid gender. anyway hair is a cultural and personal thing, not
a gender thing. not every person needs facial hair, things like that.*
So hair that falls past the shoulders, a shaved head, a beard and a
bare chin are all picks on the same list as a coat's colour, taken off
the seed and attached to nobody in particular. Three in five already
have no whiskers at all. Reading "no genders" as "no long hair" would
narrow the crowd in the name of a decision that was about something
else.

## Out of scope

Fingers, hair that moves, and a face modelled rather than marked. Spec
0033's bar is somebody who reads as a person without inviting a close
look, and everything here is held to it: the mirrors are the one place
you get close, and the test of each chip is whether it survives that
without asking for the next level of detail.
