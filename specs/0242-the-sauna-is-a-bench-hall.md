# 0242 — The sauna is a bench hall

**Status:** implemented
**Date:** 2026-12-10

## Goal

Make the sauna bigger in the way that was asked for twice, which means more
room to sit and not more floor to cross.

## Why there is anything to fix

Jake, 2026-12-09: *the sauna could be bigger.* It went from 8.1 square metres
to 13, all of it length, and spec 0221 wrote down why width was not available:
the box fits a slot 3.0 wide between the stairwell's side wall and the room's
end wall.

Jake, 2026-12-10: *the sauna could still be bigger.*

The same note twice is the first answer being wrong, and it was. The bench ran
across the back wall and nowhere else: 2.4 metres of it at the end of a box
4.8 deep. Lengthening that box added bare floor between the door and the only
seat in the room, so the sauna got bigger and emptier in the same change, and
what it read as was a corridor with a bench at the end.

## Behavior

`SAUNA` is 2.7 by 2.4 by 7.2, and the benches run down both long walls as
well as across the back, two tiers apiece. 2.4 metres of bench a tier before,
13.6 now, over 19.4 square metres of floor.

The sides run from where the back bench ends to `BENCH_CLEARS` short of the
stove, both the same length. Only one of them has the stove on it; the other
could carry on to the door and does not, because two benches facing each other
across a gangway are one bench and a metre's difference between them is a
thing you would feel sitting down.

The back bench runs wall to wall now rather than stopping half a timber short
of each side, so the three meet. They do not overlap: two bench tops in one
plane is the speckle this building has drawn seven times.

`SAUNA_RANGE` follows the box to 7.6, the furthest corner from the stove being
7.3 away. Height did not move. The room is 4.0 tall and the sauna's roof has
1.6 of air over it, so this was free as well and was not taken: the heat in a
sauna is at the top, and a tall one puts it over the head of everybody sitting
down.

## Acceptance criteria

- you can walk the length of it to the back bench — `spa::tests::you_can_walk_the_length_of_the_sauna`
- its benches are under its ceiling and clear of its stove — `spa::tests::the_benches_fit_in_the_sauna`
- the stove's lamp still reaches the far end — `spa::tests::the_stove_reaches_the_far_end_of_the_sauna`
- and nothing of the room it stands in is inside it — `spa::tests::nothing_of_the_baths_stands_in_the_sauna`

## Out of scope

- Legs or an apron under the benches. They are slabs with air under them,
  which is what they were when there were two of them, and six of them is
  six times as much of it on show. It is a furnishing question and not a
  sizing one.
- The width. Spec 0221 settled it and the stairwell has not moved.
- A third tier. The headroom is there for one and a sauna with three is a
  grandstand.
