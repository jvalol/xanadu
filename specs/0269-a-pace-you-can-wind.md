# 0269 — A pace you can wind

**Status:** implemented

**Date:** 2026-12-11

## Goal

Shift and the plus and minus keys wind how fast you get about.

## Why there is anything to fix

Jake, 2026-12-11: *it can be slow to move around, maybe a shift with a +
or - key could adjust velocity.*

Walking is `SPEED`, 4.2 m/s, and holding Shift doubles it. Inside the
building that is the whole of the range. The baths are 83 m end to end
and the only way across them is one of two speeds, neither chosen.

Spec 0147's stretch is not an answer to this. It is a ramp for the world:
out over a planet 213 km in radius it reaches 400, and anywhere near
anything worth stopping at it falls back to one, which is exactly where
this complaint lives.

## Behavior

Five rungs, `PACES`, from half a walk to eight times one, starting on the
rung that changes nothing. Shift and plus goes up one, Shift and minus
goes down one, and each end is an end rather than a wrap.

**Rungs and not a slider**, because a pace shown as 2.6 is a number
nobody can mean to be on, and a ladder that doubles is one somebody can
count their way back along.

**The rung multiplies the pace** and does not replace it, so a run is
still twice a walk, wading is still `spa::WADE`, and the world's own
stretch still does what spec 0147 says it does.

**The same two keys, with Shift.** There are no others with a more and a
less printed on them, and the two jobs they now have are both a more and
a less. Shift is already the key that means faster, so Shift and a plus
meaning faster still is a reading somebody arrives at rather than learns.

**The plate says the rung, and only off the built one.** A line that is
always there is a line nobody reads.

## Acceptance criteria

- shifted they wind the pace and leave the writing alone, plain they do the opposite, each end holds, the rung multiplies what `pace` returns, and the plate says which rung — `tests::shift_and_the_plus_keys_wind_the_pace`
- the list behind H still names every key the building binds, and names each one once — `keys::tests::every_key_the_arcade_binds_is_in_the_list`, `keys::tests::each_key_is_named_once`

## Out of scope

A rung for flight of its own. Flight is `FLIES` times the pace already,
so it winds with everything else.

A row of its own in the list behind H. A key may be in one row only, and
the reason that rule is there is that a reader looking a key up should
find one answer, so the row these were already in says both jobs.
