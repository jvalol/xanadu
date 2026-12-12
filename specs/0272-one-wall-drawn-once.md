# 0272 — One wall, drawn once

**Status:** implemented

**Date:** 2026-12-11

## Goal

No two faces of the building's outside skin lie in one plane.

## Why there is anything to fix

Jake, 2026-12-11, with a clip of the tall wing's west wall taken from out
in the field: *stippling on the walls is there.* The camera did not move
through that clip. Only the sun did, and the stipple moved with it, which
is what two exposed faces in one plane do.

`Room::outside` drew a face for every lid, and a face runs from the lid's
top down to the ground. The tall wing's lid is x -12.70 to -2.70 at 7.00
and three storey lids sit under it at 3.21, so the plane x = -12.70
carried two whole sets of faces: one 0.10 to 7.00 and one 0.00 to 3.21,
the same wall said twice. Their bays were a few centimetres out of step
with each other, because each set probes into the wall from its own lid's
edge, so the two did not even agree where a bay ended.

Forty-five such pairs over the building.

This is the eighth time this fault has been found here and the first time
it was found anywhere but by eye. The seven before it were a patch over
the books, stripes round the pool, a chequerboard down a wall, a sign on
panelling, the sky in patches, a floor over a garden, and the underside
of a neon can.

## Behavior

`roof::topmost` moves to `room::topmost` and `Room::outside` goes by it,
so a lid with another lid over it contributes no faces.

Dropping those faces loses nothing. A covered lid's sides are at or
inside the covering lid's sides, so each is either the same wall, already
drawn by the taller lid, or a wall inside the building, which the skin
was never for.

The roofs already went by `topmost`, which is why it exists. It is a fact
about lids and belongs with them rather than in the module that happened
to need it first.

## Acceptance criteria

- No two faces of the skin lie in one plane and overlap — `room::tests::no_two_faces_of_the_skin_share_a_plane`
- The four roofs are still four — `roof::tests::the_building_wears_four_roofs`
- No roof sits inside the building — `roof::tests::no_roof_is_under_a_storey`
- What the skin draws is unchanged where it was right — `tests::the_village_well_is_drawn`

### Verified by hand

The west wall of the tall wing, from `-30 10 -16 11.55 90 -20` at 293.4,
magnified nine times: before, a patchwork of hard-edged panels at
different tones with soft blotches across them; after, one plastered wall
with the piers shading it.

## Out of scope

**The wall's own skin.** Each face still generates its own plaster at its
own size, so two neighbouring faces of one wall do not match exactly.
That is a seam and not a fight, it is what the piers are reading as here,
and nobody has asked for it.

**The other planes.** This counts every pair in `outside` and there are
now none, but `outside` is not everything the building draws. A sign, a
lamp's can or a floor's border laid by some other module can still land
in a plane something else is already in, and no test here would see it.
