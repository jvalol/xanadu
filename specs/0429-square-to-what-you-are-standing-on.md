# 0429 Square to what you are standing on

**Status:** implemented
**Date:** 2027-01-01

## Why

Jake, 2027-01-01, sent a frame of the waystation taken by `--go
waystation --spans 4`: *not ideal is it.* The shelter leans, the landing
leans, the gantry leans, all by the same twenty degrees. Nothing in the
frame is built crooked. The camera is.

`rolls_to` held the world's `Y` as up everywhere but Valhalla's ball.
That is Jake's own reading of 2026-11-30 for the village and the field,
where the lean is the point, and it was never asked of the bridge. The
arc climbs forty-four degrees round the ball over its run, and the
landing at the head of the work is a flat plate carried from that head,
so up there the world's `Y` is a vertical belonging to a field two and a
half kilometres below and several degrees round the world.

Measured at the waystation's own camera, the floor under your feet
against the world's `Y`:

| spans | out | `valhalla::stands` |
| --- | --- | --- |
| 1 | 7.9° | nothing |
| 2 | 15.1° | nothing |
| 3 | 22.3° | nothing |
| 4 | 29.5° | nothing |
| 5 | 36.7° | nothing |
| 6 | 43.9° | the ball, itself 9.5° off the plate |

**Why it took a building to see it.** A tilt picked up by walking west
is a rotation about the north-south axis, and looked at along the
bridge that is all pitch, which a climb swallows. `--go bridge-head`
looks due west and comes back level. The waystation's camera looks
north-west and turns the same tilt into roll, and a gable end and four
posts are the first thing up there with a vertical line to read it
against.

This is the reading Jake gave the yard on 2026-12-16 — *i'm mostly
annoyed by the camera not being vertically perpendicular to the globe as
i walk around* — applied to the one piece of ground up here that was left
out of it. Asked on 2027-01-01 whether it should hold on the landing
alone or the whole bridge: *square to what you're standing on everywhere
on the bridge.*

## What it does

`rolls_to` asks `world::stood_on` first, and on the bridge that answer
is the answer. Off the bridge nothing changes: Valhalla's ball is asked
as before, and the village and the field keep the world's `Y`.

The deck's treads are laid box by box on the ball, so their tops are
square to it, and the landing's plate is carried from the head, so its
top is the plate's own up. One question covers both, and the swing from
one to the other is eased by `ROLLS_AT` like every other change of up.

## Acceptance criteria

**The view is square to the ground under it, anywhere on the bridge or
the ball.** — `tests::the_view_rolls_square_to_the_ball_you_walk_on`,
which held the ball's up and `Y` on the landing and now holds one
question instead of two. Walked east out of the yard, so it covers the
hand-off both ways.

**And it rolls onto it rather than cutting.** — the same test's
`ROLLS_AT` half, unchanged.

## Out of scope

**The village and the field.** Jake's 2026-11-30 reading stands and this
does not touch it.

**Everything the lean was hiding.** Standing square to a landing at
sixty-six degrees of approach is not the same as the approach being
good; the brow is still not built, and spec 0428 lists it.
