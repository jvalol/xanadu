# 0280: a cabin is a room with a fire in it

**Status:** implemented
**Date:** 2026-12-12

## Goal

Walk into any of the six and you are in somebody's house.

## What is in one

The six village cabins get a room. Spec 0277 made every building hollow and
0278 furnished the barn; the six that are not the barn were plastered boxes
with a door.

Each gets the same room, fitted to its own walls: a hearth in the middle of
the wall opposite the door, a table and two benches in front of it, a
dresser against one end, a settle against the other, and a skirting round
the foot of the walls.

## Why one room six times

The six are between five and eight metres each way and all face the street.
Six bespoke rooms is six times the work for a difference nobody standing in
one of them can see, and six copies of one room written six times is five
chances to change one and miss the rest. `cabin.rs` writes it once and
[`village::place`] fits it, which is the same frame `barn.rs` has used since
0278. That function moved out of `barn.rs` into `village.rs` in this spec so
that the barn and the cabins are not two frames that happen to agree.

## The lamp was above the ceiling

Every building hung its lamp at 0.45 of its eaves. In a cabin nine metres to
its eaves that is four metres up, which since 0277 is inside the filled
block over the ground floor's ceiling: a light with nothing making it,
washing the one room you can stand in from above its ceiling.

A cabin's lamp is its fire now. The barn has no storey over it, so its lamp
stays where it was and `barn::lantern` is still built round it;
`village::lamp_in` is the one place that answers the question.

The light sits half a metre in front of the breast rather than in the
firebox. A light behind the breast's own front face leaves that face unlit,
and the breast is the largest thing in the room: at the back of the firebox
it came out a slab of black with a fire in a hole in it.

## Two numbers that look like one

`cabin::fire` is where the light is and `cabin::hearthside` is where a body
stands at it. In a room this size they are a hand apart, and either would
have done as the other until the reason behind one changed. The light's
number comes from where a breast's front face stops being lit; the
hearthside's comes from the middle of the walkway between the hearth and the
bench. Each says its own.

## One fire in two places

The flames are `cellar::flames`, which the hall's hearth already drew as
three shaped meshes on three beats. That trio moved out of `main.rs` into
`cellar.rs` here so the two fires are one fire. Written twice they would
have looked alike until somebody changed one.

## What this does not do

No bed and no stair. A bed belongs in the storeys over this one, which is
what they are for, and a stair to a floor that is still a filled block is a
stair into a wall. The windows are still painted on the outside, so the one
daylight in a cabin is its open door.

## Tests

- `cabin::tests::every_cabin_is_walked_from_its_door_to_the_fire`
- `cabin::tests::nothing_in_a_cabin_stands_inside_its_door`
- `cabin::tests::every_room_keeps_its_lamp_inside_itself`, which spec 0282
  renamed from `every_cabins_lamp_is_in_the_room_you_can_stand_in` when
  every storey became a room and there was more than one of them
