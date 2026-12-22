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

## What the canon is, and what it is not for

The body has been on Richer's 7.5-head figure since November and most of
it holds: 7.52 heads tall, shoulders 1.96 heads across, hips 1.52, the
foot 1.04 heads long, a hand 0.76 of a head. What went wrong with the
arms was not the absence of a canon but nobody checking the fix against
the one already written down, which is why the arm now has a test rather
than a comment.

What a drawing canon cannot give is the two things left on the list. It
describes one idealised figure, so it says nothing about how men and
women differ and nothing about spread, and spread is what variety is.
For those the source is **ANSUR II**: 93 measurements on 6,068 US Army
personnel, 4,082 men and 1,986 women, released publicly in 2017 as two
CSVs, with the 3D scans withheld. That gives real figures for shoulder
breadth, hip breadth and stature by sex, and percentiles, so a build
spread stops being a hand either way and becomes the actual 5th to 95th.

Its licence has not been read yet. The measurements would be numbers in
a comment rather than a file in the repo, but that is still a question
to answer before leaning on it.

## Acceptance criteria

- The fingertips hang at 0.39 of the height. —
  `people::tests::a_hand_hangs_where_the_canon_puts_it`
- A head is 0.66 of its height across and 0.85 through. —
  `people::tests::a_head_is_not_round`
- The eyes stand proud of the skull they are set in. —
  `people::tests::the_eyes_sit_proud_of_the_skull_they_are_set_in`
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

### Verified by hand

- The shoulders slope rather than carrying a ball apiece, the hands hang
  as hands, and the coat ends over the hips. — stand in the mirror
  corridor:
  `--pose "-14.875,0.00,0.65,1.55,-90.0,0.0,113.3" --picture-for 1.5 --record /tmp/xanadu.play`
- The crowd no longer repeats every four. — `--go village`, and look up
  the street.

## What is left

In the order it is worth doing, which is the order of how much each one
buys.

- **Facial features**: a nose on the uncarved heads, and beards and
  moustaches, which want to be colour on the lower face rather than
  geometry.
- **Women.** There is one body with a height and build spread of about a
  hand, which is most of why they all read the same. This is a second
  build and its own wardrobe, not a recolour, and it is the biggest
  piece left.
- **Variety across the rest**: skin, coats, and a build spread wider
  than it has.

## Out of scope

Fingers, hair that moves, and a face modelled rather than marked. Spec
0033's bar is somebody who reads as a person without inviting a close
look, and everything here is held to it: the mirrors are the one place
you get close, and the test of each chip is whether it survives that
without asking for the next level of detail.
