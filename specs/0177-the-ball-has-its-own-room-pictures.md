# 0177 The ball has its own room pictures

**Status:** implemented
**Date:** 2026-12-05

## Goal

Every room's reference picture exists for both worlds, so the suite that
holds the building is the one whose ground you are standing on.

## Why there is anything to fix

`world::round` went to `!asked_for("--flat")` on 2026-11-30 and the test
suite stayed flat, because seventeen references had been drawn on the flat
world and nobody had retaken them. Twenty by 2026-12-05. `./check-all` runs
`cargo test` with nothing set, so the only world any of these pictures held
was the one you need an argument to see.

Jake: *retake the round picture references*.

## And one pose did not stand in its room

Retaking them is what found it. Nineteen of the twenty came back as
pictures of their rooms; `valhalla-hall` came back as a field of olive
slabs running off to an open sky, which is the hall's roof seen from on top
of it.

**A pose's `y` is a height over the flat plane, and the building is on the
ball.** The sphere falls away from that plane by the sagitta, which spec
0136 gives as four centimetres across the garden and which is 3.75 metres
at Valhalla, 154 metres out at the top of Bifrost. Set raw
on `Arcade::at`, which is a world position everywhere else, the camera
opened above the hall and fell to its roof. Four heights at the same spot
say it plainly: 20 is the field below, 22.4 and 24 are inside the hall, and
26.04, the height the pose asks for, is the shingles.

**And the eye with it.** It was set to `at.y`, the flat number, while the
feet were wherever the body ended up. At Valhalla that is 3.8 metres apart,
and `EYE_TRAILS` walks the difference back a step a frame. It is read off
the feet now, along your own up, which is what `update` measures.

**Both of these were written twice**, in `posed` and in `drawn_dark`, which
is why `stood` exists now. The lights-off control stands near the middle of
the world, where neither fault shows.

## Behavior

**`reference`, in `main`'s own tests, picks a folder by world.**
`tests/rooms` on the flat one and `tests/rooms/round` on the ball. It is
the single place that answers where a reference lives, and every picture
test in the building goes through it, the eleven that build their own scene
included.

**Two folders rather than a list of the rooms that move**, because indoors
is not the line. The mirror corridor moves by 0.4 per cent of its pixels
and the readout by 0.6, against a tolerance of 0.2: both are inside the
building, and what reaches them is light off a ground that curves. A list
would have to be maintained by hand against a number nobody can predict.

**`rooms::the_tests_and_the_photographer_share_a_pose` asks for it too.**
It spelled the path out a second time, which under this change would have
gone on reading the flat folder whichever world was running: the
published-room check would have passed on a reference that is not the one
its own test holds the room against.

**`stood` is the one account of where a staged camera stands**, and it
places the pose and measures the eye along the local up. `world::placed` is
the identity on the flat world and `at.dot(Vec3::Y)` is `at.y`, so the flat
pictures do not move at all. The runtime's own staged shot is placed the
same way, or `--screenshot=valhalla-hall` would publish the roof the test
stopped holding.

**Thirteen of the thirty-three agree between the worlds and get a round
copy anyway.** A reference that exists is one `BLESS` wrote, and the folder
is what says which world a picture is of; a folder with holes in it would
mean the flat picture standing in for a round one, silently, for exactly as
long as the two happen to agree.

## What the ball changed

The whole frame, in most of them. Twenty moved, from 0.4 per cent to 99.7.
These are what the suite reported on 2026-12-05, holding the ball's frames
against the flat references, and they are from before the pose was placed:
`valhalla-hall` at 99.4 is the roof and not the hall.

| | moved | | moved |
| --- | --- | --- | --- |
| moon | 99.7% | village | 66.6% |
| valhalla-hall | 99.4% | behind | 65.6% |
| sun | 99.2% | sky-clear | 65.1% |
| steading | 96.4% | village-horses | 52.4% |
| moon-behind-cloud | 96.2% | garden | 37.0% |
| horizon | 94.5% | figure | 15.7% |
| village-well | 89.1% | readout | 0.6% |
| village-common | 86.7% | mirrors | 0.4% |
| pond | 79.1% | | |
| field | 70.6% | | |
| bridge | 67.3% | | |
| village-cook | 66.8% | | |

## Acceptance criteria

- A published room has a reference in the folder of the world the test is
  running on. — `rooms::tests::the_tests_and_the_photographer_share_a_pose`
- Every room picture holds on the ball. — `ROUND=1 cargo test --release`
- Every room picture holds on the flat world, unchanged. —
  `cargo test --release`
- A staged camera comes to rest where its pose puts it, on either world. —
  the drift check in `posed`, which reads flat now and so has something to
  compare: raw, both sides were in the same wrong frame and agreed. Put the
  placing back and Valhalla fails it by 1.37 metres.

### Verified by hand

- The twenty frames the ball moved, looked at one at a time against their
  flat twins.
- `--screenshot=valhalla-hall` on the ball is the hall's inside, not its
  roof.

## Out of scope

**The published pictures.** `../refresh-screenshots` passes `--flat` to the
arcade and says why in its own comment: three poses came back wrong on a
ball 318 metres in radius, framed as they were for a world with a far
distance in it. The radius is 3183 now and that comment's reason is worth
re-testing, but what goes on the site is a separate question from what the
tests hold.

**`world::round` itself.** The flat suite stays the default, because the
published clip is filmed flat and the flat branches of `tour::film_at` and
`moon::seen_from` are only run by it.
