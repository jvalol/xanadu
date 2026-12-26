# 0352 The ride gets up to pace

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, after working the crane for a second time: *using the gantry could be
smoother.*

## What was wrong

A span wound out at one flat pace, and the pace was written down as a
decision: a thing being laid goes at the speed it goes at, and an eased span
would slide into place rather than be laid. Spec 0119 says that, and for the
span it was about it was right. Nobody was on it. You watched one arrive from
the garden.

Spec 0315 made it the wrong reading, three days before this. The landing
rides the head of the work, so what the crane winds out now carries you with
it, and the pace the deck grows at is the pace you are moved at.

Measured off his own run, standing three metres from the head with four spans
owed:

| | |
| --- | --- |
| the frame the press landed on | 1.41 m, which is 84 m/s |
| the frame before it | nothing |
| the middle of the span | 100 to 130 m/s, rising as the bridge steepens |
| the last frame of the span | 2.56 m, which is 154 m/s |
| the frame after it | nothing |

Four presses, four of those. The pace in the middle is not the complaint:
eighty to a hundred and fifty metres a second up a bridge you are building is
the ride. The two ends are, and there is no ramp at either: a standstill and
then eighty-four metres a second between one frame and the next.

## Behavior

**The deck gets up to pace and comes off it again.** `RAMPS` is a second of
the six, half at each end. The first frame of a press moves the head 2.8
centimetres where it moved 1.4 metres, and the last frame moves 7.8
centimetres where it moved 2.56 metres.

**A span still takes `WINDS`.** The pace held in the middle is a span over
`WINDS` less the ramp, so what the two ends do not travel the quicker middle
makes back. Measured at 5.95 seconds against the six the arithmetic asks for.

**The brake is a steady deceleration and not a curve laid over the span.**
The pace is capped at the square root of twice the deceleration by what is
left, which is the fastest it can be going and still stop on what is owed, so
it lands exactly there rather than near it. A finished bridge reads 1.0, which
the landing asks for, and the last frames are millimetres each.

**A press while a span is already going out is the same journey gone
longer.** The pace is carried between frames rather than worked out from where
the deck has got to, and the brake reads what is owed rather than the end of
the span in front of it. Press again half way out and the ride does not
notice the join: the brake lets go and it holds the pace it already had. That
is the case the crane is actually worked in, since you can stand on the
landing and press again while it carries you.

**And the ride is asked of the landing you are standing on.** This is the
fault the pace uncovered rather than caused. Whether the head carries you was
read off the reach the winding had just advanced to, against a body that had
not moved yet, so a frame of the head's own travel counted as that far back
along the landing. The slab is ten metres; at sixty frames a second the head
moves two or three of them, which fits inside it, and at the twenty frames
`MAX_DELTA_TIME` allows for it moves eight, which does not. Jake's machine was
building this gate while he flew: *i fell off almost immediately.*

`the_trail_walks_itself_to_heimdall` fell off with him on the first run of the
eased pace, 2600 metres short of the watchman, because a quarter of a metre
more in the longest frame was all that was left in the slab. Asked of the
reach the body is standing on, a whole span of twentieth-of-a-second frames
leaves it on the landing; asked of the one the head has gone to, it is 326
metres behind.

## Acceptance criteria

- A span sets off and comes to rest rather than jumping: the first frame, the
  last frame, and the biggest change from one frame to the next are each
  under a twentieth of the biggest frame.
  `bridge::tests::a_span_sets_off_and_comes_to_rest`
- A press while one is going out does not slow the ride below the pace it was
  already holding. `bridge::tests::a_press_while_a_span_is_going_out_does_not_slow_the_ride`
- A span still takes `WINDS`, within a tenth of a second, and lands exactly on
  what is owed. `bridge::tests::a_span_takes_time_to_arrive`
- A frame as long as the engine allows does not leave a body standing where
  the landing was. `tests::the_landing_carries_you_through_a_long_frame`
- The walk that works the crane on its way to Heimdall still gets there.
  `tests::the_trail_walks_itself_to_heimdall`
- The stone on the jib is still being laid for exactly as long as the span is
  winding, which is read off the two reaches and so is unchanged by the pace
  between them. `bridge::tests::a_span_is_being_laid_for_exactly_as_long_as_it_is_winding`

## What this does not do

The pace is one span over six seconds and the spans are not the same length:
the deck's arc steepens as it climbs, so the same fraction of the run covers
more metres near the top. The ride still accelerates from 79 to 170 metres a
second across one span for that reason. It reads as a bridge getting steeper,
which is what it is, and winding at a constant pace in metres instead would
make a span take as long as it is long. That is a separate question and this
spec does not answer it.
