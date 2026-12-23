# 0338 A landmark is somewhere you can leave

**Status:** implemented
**Date:** 2026-12-23

## Goal

`--go garden` should not drop you in the pond.

## What Jake asked for

2026-12-23, after running `./stand --go garden --sky fair`: *i think i
probably shouldn't start inside the pond if i can't get out.*

## Why he was in it

`rooms::shots` has said *the garden from its way in* since the picture was
written, and handed the camera `garden::at`, which is the middle of the
garden's ground. That was a spot on the gravel when the garden was gravel.
The pond was built afterwards at `at + POND_AT`, a metre and a bit off that
middle, and swallowed it. With its kerb the pond runs x -15.90 to -8.00 and
z 13.40 to 19.70; `at` is (-10.85, 15.15).

The middle of a room's ground and a place to stand in it are two questions
that happened to have one answer, so one of them moved and nothing said so.

## Why he could not get out

The bed lies at -0.49 and the kerb's top at `BANK_UP`, 0.46, so leaving the
water is a climb of 0.95 where `walk::STEP` is 0.42.

That same kerb is why this had never happened to anyone walking. At 0.46 it
is four centimetres over a step, so you cannot get into the pond from the
gravel either. The only way in is to be put in, and a landmark is the one
thing that puts you anywhere.

So the pond keeps its depth and its kerb. Nothing about the water is wrong;
what was wrong is being teleported past a wall that works.

## Behaviour

`garden::standing` is where somebody coming in through the way in stands:
`STOOD_IN` past the wall's inside face, in the middle of the opening's
width. `rooms::shots` uses it for the garden's picture, which is a diagonal
view across the whole garden at the pond rather than a view from inside the
water.

`garden::at` keeps its own job and its own name.

## Criteria

- no landmark stands inside the pond and its kerb — `tests::no_landmark_stands_you_in_the_pond`
