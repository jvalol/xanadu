# 0249 — One rebuild a frame

**Status:** implemented
**Date:** 2026-12-10

## Goal

Stop the baths stuttering.

## Why there is anything to fix

Jake made a clip and said the framerate felt choppy. It was not a lower
rate. It was three periodic rebuilds landing on the same frames.

The baths rebuild four things on the processor rather than drawing them:

| What | Cost | Rate |
| --- | --- | --- |
| the crust, `foam_skin` | 2.94 ms | 18 a second |
| the big bubbles on it, `lumps` | 1.80 ms | with the crust |
| the grain, `foam_face` | 3.26 ms | 10 a second |
| the net of light, `caustic_face` | 1.80 ms | 11 a second |

Three clocks, 39 cuts a second against 60 frames. Walked frame by frame
over a minute: half the frames carried nothing, 1320 carried one, 420
carried two and 60 carried all three. So eight times a second a frame did
between 5 and 9.8 ms of processor work on top of the 10.8 the baths take
on the card, and the frame beside it did none.

A frame costing 11 ms and the next 21, eight times a second, is chop. The
mean rate stays high the whole time, which is why nothing showed up as a
number and only playing it found this.

Each clock's own rate is right and spec 0200 and the rates' own docs give
the reasons. What nobody had looked at was the three of them together.

## Behavior

`spa::what_to_cut` hands out at most one rebuild a frame, choosing the one
furthest behind. A held-back rebuild runs one frame later, which at these
rates nothing can see, and 39 wanted of 60 offered leaves room for all of
them.

Furthest-behind rather than a fixed order: fixed order starves nothing at
these rates, but it lets the last in the list sit two frames behind
whenever the two above it come due together, and furthest-behind
self-corrects because a clock that has missed twice outranks one that has
missed once.

The worst frame now carries 4.74 ms rather than 9.80. The picture is
unchanged, to the pixel, by `same-picture`.

## Acceptance criteria

- none of the three falls behind — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`

**One rebuild a frame is no longer true.** Spec 0262 took the crust out
of the rotation, so a frame cuts it and may cut one other beside it. What
this spec was about, that nothing starves, is unchanged and is the half of
the test that kept its name.

## Out of scope

- Splitting the crust's own 4.74 ms, which is `foam_skin` and `lumps`
  together and is now the largest single frame's work by 2.6 times. They
  are cut off one field at one moment on purpose, so separating them means
  carrying that moment rather than just moving the call. Worth doing if
  the chop is still there; not worth doing on spec.
- The upload itself. A crust cut sends 35,753 vertices and 75,468 indices
  to the card, which is not in the 2.94 ms above and has not been timed.
