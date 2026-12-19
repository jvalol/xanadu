# 0311 The deck holds this world's up

**Status:** implemented
**Date:** 2026-12-19

## Goal

Make the eye and the feet agree about which way is up on the last stretch
of Bifröst's deck, where Valhalla's ball reaches over it.

## Why there is anything to fix

Found by spec 0310 and not caused by it. Slowing the ride and winding it
down into the head meant somebody stood, for the first time, on a stretch
of deck nobody had ever spent a frame on.

**Forty-three degrees, five frames wide, at 0.969 of the run.** The eye's
up swings from x -0.368 to x +0.359 and back. Everything measured along up
goes with it: the eye reads its height as `at.dot(over)`, so it jumped
from 2822 to 1285 and eased back over the five frames, and the camera sat
0.84 metres over the deck instead of 1.13.

**Two answers from two sources.** `rolls_to` already holds that the deck
is the one thing up here that is not Valhalla's ball, and settles it by
asking what is under your feet, with the reason written beside it: *a line
on the map cannot say where it is without cutting ball ground.* `turned`,
which is what the eye actually uses, asked only where you are, through
`valhalla::up_at`. Everywhere else up here the two agree. They part
exactly where the ball's own up reaches over the deck's last stretch,
which is 37 metres short of the top.

**It cost nothing before because nobody was there.** Those five frames are
3.6 metres of deck, and at the 520 metres a second the ride ran at, they
went by inside a single frame. Spec 0310 took the pace to 312 and wound it
down coming in, and 3.6 metres became 80 milliseconds of dipping camera.

## Behavior

`turned` asks `bridge::on_the_deck` first. On the deck the up is this
world's; off it the answer is unchanged, Valhalla's ball where you are over
it and this world otherwise.

`on_the_deck` is the deck's own account of whether you are on it, and it is
the one `ride` already acts on, so the eye and the carry now read one
answer rather than two.

The up over the deck is within a tenth of a degree of this world's at every
point along it, swept at two thousand places rather than sampled at the one
that broke: the ball is a shape and not a point.

## Acceptance criteria

- The eye's up over the deck is this world's, the whole way along. —
  `tests::the_up_over_the_deck_is_this_world_s_all_the_way_along`
- The camera stays 0.9 over the deck for the whole climb, at a walk, at a
  run, off the straight, and at four screen rates. —
  `tests::the_bridge_is_walked_up_rather_than_climbed`,
  `tests::the_bridge_is_run_up_without_falling_through_it`,
  `tests::the_bridge_is_climbed_off_the_straight_without_falling_through`,
  `tests::the_camera_stays_above_the_deck_however_fast_the_screen_is`

### Verified by hand

- Ride to the top of the finished deck and watch the last forty metres.
  The view does not dip.

## Out of scope

**The seam under the deck's east face**, spec 0298, where the bridge's lane
refuses while you stand on ball ground. Same family, deck against ball,
and deliberately left.

**The landing and anything past the deck's last tread.** `on_the_deck`
stops there and so does this. Standing on the landing you are over
Valhalla's ball and the ball's answer is the right one.
