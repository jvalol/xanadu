# 0258 — One key through three ways of getting about

**Status:** implemented
**Date:** 2026-12-10

## Goal

Walk, fly and god mode on one key, with the readout saying which one you
are in.

## Why there is anything to fix

Jake: make it easy to switch between normal, fly, and god mode while in
the app.

`G` toggled flight, and god mode was `--god` and nothing else. So the way
from a flight to god mode was to quit, retype the command line and walk
back to wherever you had got to. That is the opposite of what an
inspection key is for.

Under it, two bools: `flying` and `godly`. Four combinations for three
meanings, and the fourth, godly and not flying, is a body that falls
through the floor it is already falling through. Nothing enforced the
bound because nothing could. Two fields cannot say that one of them
limits the other, which is this project's oldest fault wearing a
different hat.

## Behavior

`Going` is one state with three cases, and `G` walks them: underfoot, flying,
godly, and round. `flies` and `godly` are questions asked of it rather
than fields beside it.

The order is the order they let you do more, so the stop that can put you
outside the building is the one furthest from where you start.

The place readout names the one you are in, beside the command line that
started the run. The two stop agreeing the moment `G` is pressed, which is
why both are on the line. It is bare for the reason the rest of that line
is bare: `--walking`, `--fly` and `--god` are three words `--help` already
prints, so they are the command line coming back rather than anything
written for a player.

## Acceptance criteria

- G walks the three and comes back, and the readout names each one — `tests::g_walks_the_three_ways_of_getting_about_and_comes_back`
- a flight is stopped by the ground and god mode is not — `tests::a_flight_stops_at_the_ground_and_god_mode_does_not`
- a run in the air tilts further than one on its feet — `tests::a_flight_tilts_further_than_a_walk`
- the flags still say which one a run starts in — `tests::walking_takes_back_the_flight_a_pose_asked_for`

## Out of scope

- A key for each of the three. One key and three stops is what the four
  other inspection keys already read like, and two keys would put the
  fourth combination back.
- Doing anything about where you are standing when god mode goes off. The
  next frame has gravity in it and you fall, which is what spec 0087 says
  about landing and is still right.
