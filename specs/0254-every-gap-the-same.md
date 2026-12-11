# 0254 — Every gap the same

**Status:** implemented
**Date:** 2026-12-10

## Goal

Stop the baths' painted surfaces stepping.

## Why there is anything to fix

Jake, three times: the wall reflections stutter.

Measured, the caustic's gaps over ten seconds were 3 frames nineteen
times, 4 thirty-one times, 5 twenty-one, 6 once, 7 ten, 8 nineteen and 9
nine. Nominal was 5. A painted thing that moves, repainted at a third
speed and then at triple, is stutter, and 0249 put it there: that spec had
one clock cut per frame, chosen as whichever was furthest behind.

Two rules were tried and both failed, for the same reason.

- **Furthest behind** starves the slow clock. A clock at fifteen a second
  is two cuts behind about as often as a clock at eleven is one, so the
  fast pair took nearly every frame.
- **Fell due first** was better and still ran 3 to 8 frames.

The reason is not the tie-break. By the time two clocks both want a frame
the spacing is already gone, and no rule applied one frame at a time can
space a thing that is sixty frames long.

## Behavior

The second is laid out in advance and never chosen. Each clock has a
period that divides sixty and an offset no other clock lands on, so its
gap is its period and always its period. Four and four take every even
frame between them; six and six take every fourth odd one.

The caustic goes from eleven a second to ten. A period of five or six
frames with an odd length alternates parity and walks into the fast pair,
and an even gap at ten beats a ragged one at twelve.

`CUT_RATES`, `FOAM_RATE`, `FACE_RATE` and `CAUSTIC_RATE` are gone, and
`cut_rate` works the rate out of the period, because a period and a rate
are the same fact written two ways. The four `*_cut_at` counters in `main`
are gone with them: nothing is tracked, because nothing can starve.

**The frame is counted, not worked out from the clock.** Taken as
`(since * 60.0) as usize`, the gaps came out 4, 4, 4 and then a 1 and a
16: a second of game time is not sixty exact sixtieths, so some frames
landed on a slot their neighbour had and some on none.

## Acceptance criteria

- each clock cuts its own number of times a minute and every gap between its cuts is the same — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`

**The periods have moved twice since.** Spec 0261 took the crust to
`[2, 6, 6, 6]` and spec 0262 to `[1, 4, 6, 6]`. What this spec is about,
that a period is laid out in advance rather than chosen a frame at a
time, is untouched by either.

## Out of scope

- The baths' colour, which Jake raised in the same breath and is 0255.
