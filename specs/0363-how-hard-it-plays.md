# 0363 How hard it plays

**Status:** implemented
**Date:** 2026-12-27

## Goal

Jake: *raise SLICE and see how much harder it plays.*

## What SLICE actually does

Spec 0360 put the opponent's thinking on a node budget per frame
rather than a thread, because `std::thread::scope` panics the moment
it spawns under wasm. `Pondering::think` searches one root move per
call with that budget.

What was not written down is that the budget is all or nothing per
root move. If a root subtree does not fit in one slice, `worth_of`
gives up on it, the depth it belonged to is thrown away whole, and
the search is over. So the slice is not a smoothness knob with
strength as a side effect. It is the strength knob, and the depth the
opponent reaches is the depth whose largest root subtree still fits.

## What it is worth

Each value played sixteen games against the one below it, from eight
openings with the colours both ways round, until a real result:
checkmate, stalemate, the fifty-move rule, threefold or too few pieces.
None of the games was cut short by the harness, so the draws are
draws.

| slice | depth | score against the one below | worst slice |
| --- | --- | --- | --- |
| 25,000 | 5 | — | 17 ms |
| 50,000 | 6 | 56% (+2 =14 -0) | 31 ms |
| 200,000 | 6 | 69% (+6 =10 -0) | 110 ms |
| 400,000 | 6 | 69% (+6 =10 -0), same games | 218 ms |

It never lost a game to a weaker setting in thirty-two tries. Four
hundred thousand is not better than two hundred, so two hundred
thousand is where the knob stops paying and is what this sets.

## What it costs

A reply is about 200 milliseconds over two or three slices, the worst
of them near 110. That is a dropped frame or two each time the
opponent moves, and it lands while you are standing at a table having
just pressed enter, which is the one moment in this building with
nothing moving to stutter.

## The backstop was becoming a second wall

`BUDGET` is meant to be a backstop and never the usual limit. Held at
500,000, two million and eight million with the slice at two hundred
thousand, the node count does not move: 472,036 every time. It never
binds, which is right, but 472,036 is near enough to 500,000 to trip
over it in a position slightly richer than the ones measured, so it
goes to two million. Nothing is paying for the headroom.

## Acceptance criteria

- The opponent still takes a hanging queen and still finds a mate in
  one, which are the two things a budget that is too small break
  first. —
  `board::tests::the_opponent_takes_what_is_left_hanging`
- A reply ends because a root subtree will not fit in a slice, and
  not because it reached the backstop. —
  `board::tests::a_reply_stops_on_the_slice_and_not_the_backstop`
- No single slice spends more than it was allowed, which is what
  bounds the long frame. —
  `board::tests::a_reply_stops_on_the_slice_and_not_the_backstop`

## What this does not do

**It does not untie the frame cost from the depth.** A root subtree
has to fit in one slice or the whole depth goes, so the two are the
same number and cannot be set apart. Pausing inside a subtree and
picking it up next frame would untie them, and wants the search
carrying its own stack rather than the call stack's. That is the
change worth making if this ever needs to be both harder and
smoother; raising the number cannot do both.

**It does not add an opening book, a transposition table or a
difficulty setting.** The first two are the ordinary next things and
are not what was asked for. The third is a knob, and the building
does not offer knobs.
