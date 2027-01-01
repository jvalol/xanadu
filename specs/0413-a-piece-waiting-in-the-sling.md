# 0413 A piece waiting in the sling

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, standing at the gantry with `--spans 2` and a picture of the
plate: *make it so i can test it.* The gantry's own line under it read
**The sling is empty. Explore the world to earn the next piece.**

Spec 0412 lit the six seconds a span takes to wind out, and there was no
way to reach those six seconds except by playing up to them. `--spans n`
opens with n spans standing, which is n rooms answered and n laid, so
the sling is empty the moment you arrive. `--done` answers and lays
everything. Between them they cover every state but the one worth
looking at.

## Behavior

`--owed <one to six>` leaves that many rooms answered and unlaid, so the
crane has that many pieces in the sling and works straight away.

It is the one flag of the three that does not lay, which is the whole of
it: `--done` and `--spans` both lay what they give, on the reasoning
that a building reported done is a building with the bridge standing.
This one is the state that reasoning steps over.

It stacks with `--spans`, and a number past what is left is clamped to
what is left rather than refused, since the useful reading of `--spans 5
--owed 6` is every remaining piece and not a usage error. `--done` lays
the whole trail, so `--owed` beside it has nothing to give and leaves
the run alone.

Like `--spans`, nothing from the run is kept: a flag for looking at a
stage that wrote that stage over what you had built would cost you the
walk you took to build it.

## Acceptance criteria

- A run asked for pieces in the sling opens owing more than it has
  laid. — `tests::a_piece_asked_for_waits_in_the_sling`
- The pieces are the rooms the trail has not already spent. —
  `tests::the_pieces_in_the_sling_are_the_ones_not_already_laid`
- More pieces than are left is every piece that is left. —
  `tests::asking_for_more_pieces_than_remain_leaves_the_trail_whole`
- Asked for none, a run lays what it gives, as it always has. —
  `tests::a_run_that_is_not_owed_anything_stands_where_it_stood`

### Verified by hand

- Spec 0412's light, which is what this is for: open at the gantry with
  a piece in the sling and work it.

## Out of scope

Saving. This is `--spans`' kind of flag and keeps nothing.
