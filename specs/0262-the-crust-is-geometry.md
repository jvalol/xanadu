# 0262 — The crust is geometry

**Status:** implemented
**Date:** 2026-12-11

## Goal

Stop the hot tub's foam stepping, rather than stepping less often.

## Why there is anything to fix

0261 did the arithmetic and only half the job. It split the crust's cut
over threads, which took it from 3.5 ms to 1.9, and spent that on thirty
cuts a second instead of fifteen.

Filmed at Jake's own position and measured frame against frame, the foam
then ran 17.4, 3.0, 17.8, 2.3, 17.9, 1.2: half as often as before and
still a step. The jump per cut did not halve when the gap did, because
most of what a rebuild changes is the cut itself, where the triangles are
clipped and which corners exist, and that does not shrink with the gap.

Cut every frame, filmed the same way, it runs 12.1, 12.5, 13.3, 12.6,
12.4, 12.4. A ratio of 1.1 between the busiest frame and the quietest,
where fifteen a second was 18.7 and thirty was 14.7.

Jake, having read that: *do the 60.*

## Behavior

The crust leaves the rotation. `what_to_cut` returns which clocks are due
rather than one of them, `CUT_EVERY` goes to `[1, 4, 6, 6]` and `CUT_ON`
to `[0, 0, 1, 3]`: the crust every frame, the lumps every fourth, the
face and the caustic every sixth.

So the three slow clocks have the rates they had before 0261. The crust
is no longer competing with them for a frame, so the ten a second 0261
made the lumps take is given back.

**At most two land together, and the crust is always one of them.** The
lumps take even frames and the face and the caustic odd ones, so no two
of the slow three ever share. That is the whole of what the one-cut-a-
frame rule was protecting: 0251 measured the crust and the lumps at
6.28 ms against a frame of 16.7, and the same pair is 4.4 now.

The lumps stood a frame behind the crust, on `foam_cut_since`, because
0251 would not have the pair on one frame. They stand on this frame now.
`foam_cut_since` is kept and is the same value as `since`: it says which
moment the crust was cut at, which is still the right question to ask
even when the answer is always now.

## What it costs

The cut runs every frame instead of one in four, so the processor does
more of this work and not less: about 150 ms a second where it was 90.
What got cheaper is the frame, which is the thing that was showing.
Offscreen, two seconds of film went from 13.9 s to 16.1 s on this
machine, on a path drawing at 116 ms a frame and so nothing like a real
run.

## Acceptance criteria

- the crust is cut on every frame and never more than one other clock lands beside it — `spa::tests::the_crust_and_the_caustic_are_cut_every_frame`

  Renamed by spec 0263, which put the caustic on every frame too. The claim
  above is unchanged and the test still holds it; what it also holds now is
  that the caustic is cut every frame, and it counts only the lumps and the
  face as the clocks that may land beside them.
- every clock's gaps are its own period, with nothing falling behind — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`

## Out of scope

- The baths' colour, which is still open on `aim::SPA_GLOW`.
