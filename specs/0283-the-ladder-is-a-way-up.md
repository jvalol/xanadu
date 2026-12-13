# 0283: the ladder is a way up

**Status:** implemented
**Date:** 2026-12-12

## Goal

Climb the barn's ladder and stand in the hayloft.

## Why there is anything to fix

Spec 0278 gave the barn a loft, floored it, stacked bales on its edge and
drew a ladder up to it. The ladder has never worked. Jake has named it as
the one room in the village with no way in since the cabins were
furnished.

## A ladder is not a stair and the step cannot climb one

`walk::over_a_step` probes a radius and a half ahead, lifts the body to
whatever it finds there, and carries it onto it. A rung is 0.32 over the
one below, well inside `walk::STEP`, so the probe finds the next rung
every time. What it cannot do is the carry: the next rung is straight up,
not forward, so the carry walks the body into the ladder, gains nothing,
and is refused. The body stands at the foot of the ladder pressing into
it for as long as you like.

This is the same shape as spec 0282's short going, where the carry landed
inside the next riser. The step wants somewhere to put you.

## So the ladder is its own verb

`barn::ladder_hold` gives the space you have hold of the ladder in and
the way you lean to go up it. `village::on_a_ladder` runs before the walk
and instead of it: inside that box, what you ask for along the ladder is
height rather than ground.

`None` means you are not on a ladder and the walk should have you, which
covers standing at the foot of one with nothing asked for. A ladder you
cannot let go of at the bottom is a post you are tied to.

It runs before the walk in `main.rs` and not inside it. `walk::walk` has
twenty-odd callers and all but one of them are tests of rooms with no
ladder in them; a parameter they would all pass nothing for says the
ladder is everybody's business when it is the barn's.

## Off the top as a carry

At the head of a ladder your feet are at the loft's level and your body is
still a radius out from its edge, because what you have hold of is between
you and the floor you are climbing to. There is nothing under you to walk
on until you are over it, so handed back to the walk there you fall off
the ladder every frame. The last part of the climb is a carry across the
loft's lip, and `barn::tests::the_head_of_the_ladder_is_clear` says there
is nothing in the way of it.

## The back of it is the loft and not the ladder

The reach runs over the loft's lip because of that carry. Below the
boards the same ground is the loft's own floor with the barn under it,
and read as ladder it did two wrong things: a body standing behind the
ladder and asked to walk on rose into the underside of the boards, and
one backing off the loft's edge went down through them. Jake, from a
clip, with the first build in his hands: *trying the ladder from the
other side is a jerky experience*.

Past the ladder's own plane the ladder only carries you across the lip.
It goes up and down on your side of it and nowhere else.

The containment test carries a hair of slack with it. Standing on the
barn's floor puts your feet exactly on the bottom of the reach, and a
body placed behind the ladder came out a float's width under the one box
that would have had it. No test holds that: which way the float falls is
not a thing a test can pin, which is the reason for the slack rather than
an argument against it.

## What the loft turned out to be

Two things, both found by climbing it and photographing it.

It was unlit. The barn's lantern hangs at 0.45 of its eaves, which is
2.70, and the loft's boards are at 2.95: the one lamp in the building was
under the floor of the room this spec made reachable. The loft has its
own lantern now, hung from the eaves rather than from a beam, because
every beam in the barn is under the loft. (Spec 0284 raised the tie beams
to under the wall plate, so one of them crosses the loft and the lantern
hangs off that.)

And the tie beams sat at 0.62 of the barn's height, which put their
undersides half a metre over the boards. From up there that is a bar
across the room at shin height, and one you walk straight through, since
`barn::solid` leaves the beams out on the argument that nobody can reach
them. Both were right while the loft was out of reach. The beams clear a
standing body on the loft now, and they are raised together rather than
the one that crosses it: three beams in a row and a fourth out of line is
a mistake and not a roof.

The bales on the loft's edge are colliders for the same reason. They were
filtered out of `barn::solid` by their height, and a bale you walk
through is a bale that is not there.

## Tests

- `barn::tests::the_ladder_is_climbed_to_the_loft` drives the game's own
  loop, not `walk`, since the ladder is handled before the walk and
  instead of it. Controlled three ways: no ladder verb at all, which
  leaves the body on the floor; no carry off the top, which leaves it at
  the loft's height and 0.6 short of the boards; and a hold that stops at
  the loft's underside, which leaves it under them.
- `barn::tests::nothing_climbs_the_back_of_the_ladder` walks a body under
  the loft behind the ladder, and another off the loft's edge backwards.
  Controlled with the back of the ladder read as ladder again, which puts
  the first one at 2.95, the underside of the boards.
- `barn::tests::the_head_of_the_ladder_is_clear`. Controlled with the
  loft's bales moved into the ladder's head.
- `barn::tests::the_loft_has_headroom`. Controlled with the beams back at
  0.62 of the barn's height, which names the one that crosses the loft.
