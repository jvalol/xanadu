# 0428 A waystation at the head of the work

**Status:** implemented
**Date:** 2027-01-01

## Goal

Build a timber shelter on the landing at the head of the bridge, so that
arriving there is walking into somewhere rather than stopping on a slab.

## What Jake saw

Standing at the gantry with four spans up, 2027-01-01: *can you see how
this is a confusing place to land as a user on the bridge?*

His frame was reproduced from his own pose and taken apart. Three things
fill it. The gradient across the bottom is the deck's own rainbow, seen
along a six-metre road at a grazing angle, which paints a flat surface
with no feature anywhere on it. The green diagonals at the edges are the
two kerbs, each one span colour. The bar across the middle is the
landing's edge. The part spec 0426 added an hour earlier is the small
wisp at the top, and turning it off changed the frame by almost nothing,
so it is not what is confusing.

What the frame has none of is anything at a body's own size. Every
surface in it is hundreds of metres long and painted one smooth
gradient, so the eye has nothing to measure against and the picture
reads as colour rather than as the top of a bridge. Level, the same
frame would still read that way: spec 0427 takes ten degrees off the
climb and does not touch this.

Asked what should be up there, Jake picked a waystation you could stand
in.

## Behavior

**The landing grows first.** `LANDING_OUT` goes from 7 to 14 and
`LANDING_WIDE` from 10 to 22. Seven by ten is three strides with a 7.2
metre gantry straddling it, which is a ledge with a crane on it and no
room for anything else. Everything on the landing is written against
these two, so the parapet, the piers, the gantry and the way through all
follow.

**The waystation stands on the landing's north side**, clear of the
middle so that the gantry, the drop and the rest of the arc are all
still in front of you when you arrive. Six metres along the bridge by
five across, inside a landing twenty-two wide, which leaves two metres
between its south face and the gantry's north post.

**A gable end faces you as you come up.** The ridge runs along the
bridge, so what you see riding the last of the deck is a triangle on a
rectangle, which is the one silhouette nobody has to be told to read.
Eaves at 2.4 and a ridge at 3.9, against a parapet of 0.62 and a gantry
of 5.5.

**Open down its long south side**, between two corner posts. A closed
box would be a shed with a door to find; open, it is a room you can see
the inside of from the moment you arrive, and standing in it you still
have the view.

**It is built of the crane's own timber**, as `Member`s through
`draw_a_member`, so the boards are figured by spec 0354's rule and the
shelter and the gantry are made of one material rather than two that
nearly match.

**You can walk into it and you cannot walk through it.** Its floor,
three walls and two posts go into `solid_parts`' aloft list with the
landing and the gantry, which is what rides rigid from the head.

**Its eaves stop where the landing does.** The back wall flush with the
parapet's inner face puts the oversail eleven centimetres past the slab,
which is eleven centimetres of roof over a two and a half kilometre
drop. Set back by `STATION_EAVES`, the roof ends where the landing ends
and the gap behind the wall is 0.45, which is half a body and so nowhere
you can be.

**The word `--go waystation` follows the work.** It reads the live reach
the way `--go bridge` has since 2026-12-19, and carries no `at_the_end`,
because the shelter stands from the first span.

## What the landing's growth broke

Three things were written as shares of a landing ten by seven and came
apart at twenty-two by fourteen. Each is the same fault: a number said
once where two uses only happened to agree.

**The watchman** stood at `LANDING_OUT * 0.48` out and
`LANDING_WIDE * 0.20` aside, which came to 3.4 and 2.0 and were right.
What he is placed against is the road you walk up, not the platform, so
the shares became 6.7 and 4.4 and 4.4 is outside a road six across.
`WATCHMAN_OUT` and `WATCHMAN_ASIDE` are those two numbers now, said in
their own terms.

**The cloud billows** are laid down the deck's flanks at
`WIDE * 0.5 + BILLOW_OUT`, which is clear of a road six across and was
clear of a landing ten wide as well. At twenty-two the last few paces of
the flank fall over the slab. A billow that ends up over the landing is
dropped now, wherever its run laid it, the way the road's mouth already
dropped one.

**The sum of what `solid` holds** gained the waystation's shell as a
term, which is what that test is for.

## Acceptance criteria

- The waystation stands on the landing, eaves included, and nothing of
  it hangs over the edge. —
  `bridge::tests::the_waystation_stands_on_the_landing`
- It leaves the crane room to work: no box of it comes within a metre of
  any member of the gantry. —
  `bridge::tests::the_waystation_is_clear_of_the_crane`
- A lane a body wide and a body tall runs from the landing into the
  middle of the floor, crossing nothing but the boards under your feet
  and the plate over your head. —
  `bridge::tests::nothing_stands_in_the_waystations_doorway`
- It is there at every stage of the build and sits at one place off the
  head. — `bridge::tests::the_waystation_travels_with_the_work`
- The watchman still stands in the road you walk up. —
  `bridge::tests::the_watchman_is_not_in_the_way`
- No billow stands over the landing. —
  `bridge::tests::no_billow_stands_over_the_road`
- `solid` holds the shell and nothing twice. —
  `bridge::tests::it_is_there_once_every_room_has_answered`

### Verified by hand

- `--go waystation` at one, three, four and six spans: the shelter is on
  the landing at each, with the gantry's leg beside it and the deck
  arriving.
- The same at night, for the brazier.

## A lane and not a walk

The fourth criterion wants to be `walked_on` driving a body in off the
landing, which is how this building tests a way through. It cannot be,
and the reason is worth writing down rather than rediscovering.

`walked_on` takes flat coordinates and puts the body on the world with
`world::placed`. The landing does not go on the world that way: spec
0136 carries it rigidly from the head, because a plate twenty-two metres
across laid point by point has its corners where the sphere's stretch
puts them rather than where the plate is. At the head of a finished
bridge that stretch is large — `world::placed(head + 7.5 across)` comes
out 11.6 across — so a flat point handed to `walked_on` lands metres from
the landing the colliders are on, and the body walks into a parapet that
is not where the test thinks it is. Measured: a walk north from the head
stops at 6.6 of 11 with the waystation taken out of the collision list
entirely, and at the same place with it in.

So the lane is measured. What it holds is the thing a walk would have
held, which is that nothing stands between the landing and the floor.

## Out of scope

**The brow.** Sixty-six degrees of deck meeting a level slab is the
other half of what Jake reported and is not this. Easing it on the
landing's own fourteen metres is a radius of about fifteen, which is a
skate ramp; easing it in the curve costs fifty-one metres at the crest's
own radius. Neither has been tried.

**Anything the waystation is for.** A tally of the spans, a place to
spend what you have earned, a bed: all of them are reasons to go up
there a second time and none of them is why it is being built, which is
so that arriving reads as arriving.

## Second pass, 2027-01-01

**The landing is nine deep, not fourteen.** Fourteen ran into Valhalla:
Glasir's bole stood in the way in and the walk from the landing into the
hall never crossed. The width is what the shelter needed and it stays at
twenty-two; the depth was a guess and it is off. The shelter moved two
metres east to fit, and its open side came back a quarter metre, because
the gap a body walks through past the crane is set by the eaves and not
by the wall: 1.36 at the wall and 0.88 at the eaves.

**Valhalla's way in is as wide as the road.** It was as wide as the
landing, and those two were both ten and only happened to agree. A way
is as wide as the road that makes it.

**And the camera that takes its picture stands on the landing.** Three
metres east of a gable four metres in was on it; three metres east of a
gable two metres in is half a metre past the edge, and a landmark plants
a body rather than hanging one, so it fell for as long as the shot was
held. `--go waystation` came back as the field from twenty metres up at
one span and as clear sky at four. Nothing caught it because a falling
camera returns a perfectly plausible picture of somewhere. The offset is
measured off the landing's own east edge now. —
`bridge::tests::the_waystations_camera_stands_on_the_landing`

**And the room has a picture test of its own now**, which it went in
without. The head's own picture has none of the shelter in it: that
camera looks west down the line at the way through to Valhalla and the
shelter is north of it, behind the lens. So nothing in the suite drew
this room at all, and a camera falling out of the sky for the whole of
a shot went unnoticed until Jake played it. —
`tests::the_waystation_is_drawn`

## The brazier, 2027-01-01

Jake, sent the shelter lit after dark: *it looks like it's almost a
believable fire in a sconce, let's steer that direction. the texture of
the logs reads well so hang on to that.*

It is a brazier, and it is drawn by `Arcade::burn_a_ring`, the same
call the village ring and Valhalla's ring fire use. Three things were
wrong with it, and all three came of handing a half-metre pan to
numbers written for a ring two metres across.

**The wood was cordwood.** `valhalla::LOG_THICK` is 0.22, a billet for
that ring, and `ring_wood` scaled a billet's *length* to the bed it
sits on while leaving its *thickness* absolute; `ring_burns` then
counted the flame's lift off the coals in billets. On a small bed that
is three lengths of cordwood stacked in a bucket with the flame
floating a third of a metre over the top of them. Both functions are
told the thickness now, the two big fires pass `LOG_THICK` so nothing
of theirs moves, and the brazier passes `STATION_FIRE_LOG`.

**The fire was a third of the pan.** `ring_coals` lays its coals over
`RING_BED` of the width it is given, because a fire ring has stones
round it. A brazier has a rim and the fire fills the pan inside it, so
handing it the bowl's width left a bed a quarter of a metre across in
a bowl three quarters of one: a small bright thing on a large dark
base, which is exactly what a lamp looks like. `station_fire_ring`
backs the ring's width out of `STATION_FIRE_BED`, which says what it
means — how much of the pan the coals take.

**And it was not burning hard enough for its new width.** Heskestad's
height falls as a pan widens at the same power, so filling the pan
would have left a sheet of flame lying in it. Twenty-two kilowatts
went to thirty, which stands a flame about half again as tall as the
coals are wide. Sixty and seventy-six per cent of the pan were both
rendered and are both a loaf of bread on a plate; forty-four is a
flame. — `bridge::tests::the_brazier_burns_kindling`

The firewood meshes are untouched, which is the part Jake asked to
keep.

**The flame's own shape was the fourth thing, and it was the engine's.**
`res/shaders/flame.wgsl` held the flame at 0.85 of its base all the way
to the tip and opened the plume off that, which draws a cylinder with a
lid. Blitzkit's spec 0166 now closes a flame to a tip through
McCaffrey's intermittent region and opens the plume off the tip. That
change is worth more to Valhalla's yard fire, which lost a slab of grey
plume as wide as itself, than to this brazier, which is twenty-five
pixels tall from the landing.
