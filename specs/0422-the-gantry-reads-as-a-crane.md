# 0422 The gantry reads as a crane

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake, 2027-01-01, standing under the jib with a stone over his head:
*the gantry needs work. it's too plain, the pulley is just a block and
the rope runs off to the right and disappears.*

Three faults, and the third is the one that gives the other two away.

## The rope ran off and disappeared

It was one straight line, from the drum at waist height to the sheave
five metres up and four along. From underneath that is a cable crossing
the sky towards nothing you can see, and no crane is reeved that way: a
rope leaves a drum straight up, turns on a wheel, and runs along timber
after that.

It does now. Up off the drum, over a lead sheave under the head beam,
along the beam to where the jib meets it, and out under the jib to the
sheave at its tip. One leg in the air, which is the lift off the drum,
and every other leg lying in a member from end to end.

## And then it ended in a needle

With the fall reeved, Jake ran it and came back: *the rope ends in pointy
needle like shapes.* Not the reeving. The mesh.

Everything turned in this building comes off `cellar::peg_mesh`, which is
a profile with a lid on each end over six steps. The lid is meant to be
the first and last tenth of the run, but six steps put no ring at a
tenth, so the first ring past the cap lands an eighth of the way along
and the whole of that eighth is cone. On a candle an eighth is two
millimetres. On three and a half metres of fall it is thirty centimetres
of spike, at each end, and from under the jib that is what a rope looks
like: a line that thins away to a point in the air.

So the fall and the wheels are turned on `cord_mesh` now, which is three
steps with the rings exactly where the shape changes. A disc, a straight
side, a disc. The candles keep the old one.

The rope also leaves the drum on its axis rather than on the top of the
barrel, since a rope comes off a drum wound on it, and an end cut flat
against the barrel's skin is an end you can see.

## The pulley was just a block

One iron box. A block is a wheel held between two cheeks on a pin, and
that is three parts: the cheeks stand out to the sides and the wheel
turns in the gap between them. The sheave at the jib's tip had the
opposite half of the same fault, a wheel with nothing holding it, so it
has its strap now.

## It was too plain

The biggest thing in that frame is the stone in the sling, and it was a
bare slab. The five stacked on the landing behind it have not been bare
slabs since spec 0313, whose whole answer to *these colored blocks don't
convey meaning* was that a block is the span it becomes: a stone with a
strip of the rainbow lying on it, a kerb either side wearing the colour
of the room that paid for it, and that room's own token on its end.

The one in the sling is the next span. It is the same object, and it was
the same object drawn two ways, which is how it came to be bare. There
is one `block_of` now and `slung` is a caller of it, so the thing
hanging in the crane is built by what builds the stack.

`slung` reads the trail for that, rather than a count of what is owed,
because a block knows which room paid for it and a count cannot say. The
room is the first given and not laid, and while a span is going down it
is the last one laid: the press spends the owing and lays the span in
one breath, so for those six seconds the trail already counts the stone
in the air as laid.

## Acceptance criteria

- One leg of the fall is upright and every other lies in a member of the
  crane. — `bridge::tests::the_fall_lies_on_the_frame`
- The stone in the sling is the span it becomes, wearing its room's
  colour. — `bridge::tests::the_stone_in_the_sling_is_the_span_it_becomes`
- The block is a wheel between two cheeks. —
  `bridge::tests::the_block_is_a_wheel_between_two_cheeks`
- The rope is a cylinder and not a spike. —
  `cellar::tests::the_cord_is_straight_from_end_to_end`

## Verified by hand

    ./target/release/xanadu --pose "-1849.31 2279.96 26.30 2281.42 -93.8 18.3 69.0" --spans 5 --owed 1 --record /tmp/xanadu.play

## Out of scope

The silhouette from the village, which is still a frame against the sky
and is meant to be. This is about the distance you work it from.
