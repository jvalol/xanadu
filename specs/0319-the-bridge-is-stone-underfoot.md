# 0319 The bridge is stone underfoot

**Status:** implemented
**Date:** 2026-12-19

## Goal

Give Bifröst a floor. Nothing in `noise` knew the bridge existed, so the
deck and the landing at its head both answered field: gravel until spec
0318 and grass after it, two and a half thousand metres up on a slab.

## Why there is anything to fix

Jake, 2026-12-19: *fix the landing at the top too.*

Found in the replay of an earlier clip and told to him before he asked:
at 71.9 seconds he is standing on the head of the work at a placed x of
-2191 and a y of 2168, and `room_at` answers `Field`. There is no room
up there and never was.

## Behavior

`bridge::on_the_bridge(reaches, at, far)` is the deck or the landing's
slab. `bridge::slab` is the slab said apart from the parapet, which
`landing` now builds from, so the floor of the landing has one account
rather than an index into a list.

`noise::underfoot` asks it first and answers `Tile`.

**Not a room, and not in `room_at`.** `plan::cut` reads `room_at` of
every solid box's middle, so a `Room` for the bridge would take a
landing twelve hundred metres west and two and a half thousand up into
the building's plan. Spec 0040 wrote that warning down for the space
behind the wall: a plan cannot hold a corridor and an astronomical unit
at one scale. The bridge is not a room of this building, so the question
is asked where it belongs, which is the one about what is under a foot.

**Tile, which is the hard floor this building has.** Spec 0313: a block
is stone with its top painted, and the landing is the same stone. There
was a `stone` set and `res/steps/README.md` says why it is gone, which
is that it sounded like walking on pebbles in a room with a wooden
floor. Tile is reverberant where open stone is not. It is the nearest
thing in here to standing on a slab, and it is a pick rather than a
finding.

**The deck is silent anyway**, because the ride carries you and spec
0316 took the footfalls off a body being carried. What this is audible
for is the landing, which is where you are let go and walk.

`underfoot` takes the deck's reach now, since the landing rides the head
of the work, and flattens the point it is given: everything else in
there is asked of the placed point and near the building the two agree,
which twelve hundred metres out they do not.

## Acceptance criteria

- The landing, its east lip and the last of the deck are stone at every
  stage, and the steading a stride west of the slab is not. —
  `noise::tests::the_top_of_the_bridge_is_stone_and_the_ground_beside_it_is_not`

### Verified by hand

- Ride up and walk about on the landing. — `./stand --go bridge`

## Out of scope

**A stone set of its own**, which spec 0320 did the same day. Four
recordings of a foot on a flat slab in the open, and `Underfoot::Stone`
in place of the tile this spec borrowed. What is written below about
tile is what the bridge sounded like between the two.

**Asgard's own ground**, which is grass and reads as grass, and the hall
inside it, which does not have a floor of its own either.
