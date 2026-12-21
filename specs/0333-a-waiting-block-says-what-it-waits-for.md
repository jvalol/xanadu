# 0333 A waiting block says what it waits for

**Status:** implemented
**Date:** 2026-12-21

## Goal

Make a waiting block answer in words when you look at it, instead of
asking you to read an emblem.

## What Jake asked for

2026-12-21, standing at the stack on the landing at three spans: *even
I'm not sure what these clues on the sides of blocks mean.*

He wrote the clues. Spec 0329 put them there because he had asked for
them, in his own words: *i still feel like those blocks could have more
obvious clues other than color.* The author of the request cannot read
the answer to it, which is as plain a verdict as this building gets.

## Why it did not read

This is the fourth go at one question. Spec 0313 painted the blocks and
he said *these colored blocks don't convey meaning*. Spec 0329 replaced
the paint with an emblem borrowed off each room. Spec 0330 sharpened
those emblems, sinking them in a panel and splitting the three that
were two shapes, because *the clues need a little more clarity, they
read as random*. What is on a block today is the gallery's own picture,
the tesseract off its plinth, three panes for the mirror corridor, the
ball on its stand, and the sun.

Those are better than a hue and they are still a rebus. Three white
bars is the mirror corridor only once you already know that is what it
is, and a pale ball and a gold ball are one shape apart in colour,
which is the thing colour was dropped for. Worse, a mark cannot say the
part that matters. The block is not waiting for *the sun*; it is
waiting for somebody to have walked all the way in to it. No emblem
carries a verb.

So the fault is not which picture. A mark on a stone is a label however
it is cut, and a label has to be learnt.

## What it does instead

The building already names what you point at. A cabinet gives its
game, a shape on the wall gives its name, the panel gives how deep you
are, the watchman speaks, the gantry says whether there is a stone in
the sling. A waiting block was the one thing on that landing you could
stand in front of and get nothing from.

It is sighted now, like the gantry and for the gantry's reason: it
stands on a landing that is wherever the deck has got to, which is a
question about the trail, so `Arcade::what_i_see` asks about it rather
than `Room`.

And the sentence it gives is the one the ledger at the foot of the
bridge already carries for that room, `says::still_held`. There is no
second account of what a block waits for. Walk out past the stone, read
a row you have not done, climb the bridge, point at the block wearing
that room's colour, and it is the same sentence.

## The ray goes to the blocks, not the blocks to the world

The gantry one stride away is sighted by taking its box, putting it
where the landing is and reading it square to the world, and `worked`
writes down why: over ten metres of crane the ground's own turn is a
thousandth of a radian. The turn it means is the fall across the yard.

The landing's whole frame is a different matter. The bridge climbs
2600 m over a globe, so the frame up there is tilted well off the
world's, and squaring a block's box against the world moves a corner
by 0.34 m with one span laid and 1.43 m with five. A block is half a
metre high. The first build did it that way and the first frame taken
of it had the crosshair on the sun and the plate saying the mirrors.

So the eye and its direction go back through the landing's own turn
and are read against the blocks where they are written. Both tests
place their eye the same way, which is why the control for this is the
one that matters: put the square map back and
`a_block_you_look_at_says_which_room_it_waits_for` fails on the second
course.

## And two of the rows did not survive being read one at a time

The ledger shows a row at a time and you arrive at it; a block puts one
line in front of you on its own. Jake read the mirrors' and the glass's
lines off a block within the hour and asked what they meant. Both are
rewritten in spec 0119, which is where that copy lives.

## The emblem stays

It is doing the other half of the job and doing it well: five blocks in
a pile plainly differ, and you can see at a glance which one you are
walking towards. What it could never do is say what the room asks. The
words are for that.

## Behavior

- Pointing at a block within `crate::room::REACH` puts its name and its
  room's outstanding line on the plate.
- The nearest block wins, so a near one in front of a far one is the
  one that answers.
- Looking anywhere else on the landing gives nothing, as before.

## Acceptance criteria

- A block you look at names its own room, looking away or standing
  back answers nothing, and where a line crosses two the near one
  answers:
  `bridge::tests::a_block_you_look_at_says_which_room_it_waits_for`
- And the whole building answers, past the gantry and past the room's
  own list: `tests::a_block_in_the_stack_says_what_it_waits_for`
