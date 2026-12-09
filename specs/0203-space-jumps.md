# 0203 Space jumps

**Status:** implemented
**Date:** 2026-12-08

## Goal

The space bar jumps, high enough to get out of the Olympic pool, and
`--go pool` puts you on the deck looking at it rather than floating in it.

## Why there is anything to fix

Jake, 2026-12-08, on spec 0201: *the size of the pool and tub are better, but
hard to get in and out of. the space key should be a jump that can get you
out. also the starting point for the pool shouldn't be in it. it should on
the ground facing it.*

The pool went from eight by five to fifty by twenty five and from one metre
deep to two. `spa::AFLOAT` floats you with your eyes over the water, so your
feet in it stand 1.52 under the deck, and `walk::STEP` reaches 0.42 of that.
The way out is one flight of steps at one end of a basin fifty metres long.
From the middle, there is no way out at all.

This building has had no jump since it was built. Nothing in it needed one,
which is how a pool you cannot leave got as far as being played.

## Behavior

**`walk::JUMP` is 7.0, against `FALL` at 22, so a jump rises 1.11 metres.**
The number is read off the one jump that has to work: 1.52 out of the water,
less the 0.42 `STEP` takes at the top. It clears that with a hand's breadth
to spare and reaches nothing a room keeps out of reach. It is a tall jump by
the world's standards and an ordinary one for this kind of game, landing
within a centimetre of the jump every first-person game of the nineties had,
which is the same problem solved against the same obstacle.

**`falling` already ran the right way for this** and nothing new carries the
jump. It is a speed with down as positive, gravity adds to it every frame,
and the ground resets it. A jump is that speed set negative once. What had to
change is the reading of whether you have landed: written only as *did you
get as far down as you asked*, a jump reported itself landed on its own first
frame, because rising is further up than standing still is. Now it turns
round with the sign, and the upward half of it is the head bump, which hands
the rest of the rise to gravity.

**Pressed and not held.** `Arcade::process_keyboard` jumps on the press, so
the key held down gives one jump and not a hover.

**Only from the ground**, which `falling` at nothing already says: `walk` has
just reset it on a tread, a floor or the water, and has not anywhere else. So
there is no second jump in the air and no second flag to say whether you are
in one. Nothing happens in a flight, where there is no floor to push off.

**`--go pool` stands you on the deck**, a metre and a half back from the
coping at the middle of the long side, looking the length of the water. In
the water is a place to be rather than a place to arrive: dropped in with
your chin at the surface you cannot see the room you have arrived in.

## Acceptance criteria

- You can jump out of the pool, and cannot walk out of it — `spa::tests::you_can_jump_out_of_the_pool`
- The pool's landmark is somewhere you can stand — `tests::you_can_stand_in_every_landmark`

## Out of scope

**A way out of the water that is not a jump.** A competition pool has a
gutter at the rim and ladders recessed into the wall, and this one has steps
at one end. Jake asked for the jump; the basin keeps what it has.

**Swimming.** You stand on `spa::afloat` and walk across it. Nothing here
changes that.

**The tub**, which already has two treads outside and a seat inside and was a
way in before this. The jump clears its rim as well, which is a side effect
rather than the point.

**What the jump sounds like.** `noise` says nothing about it.
