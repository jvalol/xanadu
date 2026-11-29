# 0082 Lights in the pool walls

**Status:** implemented
**Date:** 2026-11-15

## What this is for

Jake, 2026-11-15: subsurface pool lights that shine up through the water
surface from the pool walls.

The baths had light from the ceiling and nothing else, so the pool was a
dark blue rectangle in a lit room. A pool at night is lit from inside it,
and the thing that reads is not the fittings, it is water with light in it.

## What it does

**Six lamps in the two long walls of the basin**, three a side, 0.40 under
the still surface. The long walls and not the short ones: the short ones
are two and a half metres apart and one of them is the flight of steps.

**And each one is in a lens.** `spa::pool_lens_mesh` is a short bezel with
a lens doming out of it, turned like everything round in this building,
two-sided because it is an open shell. `spa::pool_lamps` is derived from
`spa::pool_lights` and not listed beside it, which is the rule this room
learnt the hard way when its lamps were on the ceiling and its fittings on
the wall.

**Short and bright rather than long and soft.** The first build gave each
lamp three metres over a pool eight by five, which is six lamps washing the
basin evenly: the water came up a shade paler and nothing read as a light.
2.1 metres and 1.5 of intensity gives each one somewhere of its own.

**The lens stands proud of the lining**, by its own bezel, because a lens
level with the wall is two surfaces in one plane, which is the fault this
room has had twice already.

## What the water does with it

The water is translucent, so what the room sees is the basin lit from
within, through the surface. That is most of the effect and it was there as
soon as the lamps were.

**At 0.40 the lens itself was only legible near the surface.** Seen from
across the pool the sight line ran two and a half metres through water and
Beer's law took the disc out entirely, while the pool of light it threw on
the wall still read because it is large and the lens is small. Drawn at
five heights thirteen centimetres apart, it was bright above the water line
and gone about twenty centimetres under.

**So it is at 0.20, and the lens is 0.12 across the radius.** Jake,
2026-11-15, once the surface was lit over each one. Half as far down is a
quarter of the water in the way at the angle anybody looks from, and from
the room the lights now read as points along both long edges rather than as
a wash.

The two numbers had to be settled together, which is what
`spa::tests::every_pool_light_is_under_the_water` is for. At 0.20 the lens as it
was stood two centimetres out of the water, because `POOL_LENS` is a radius
and the dome was 0.44 across. Narrowed to 0.16 it cleared the still surface
by four centimetres and an ordinary trough uncovered it; the surface was
measured reaching 0.082 above still before engine spec 0103 held it at the
coping, and it drops about as far the other way. 0.12 puts the top of it
`FREEBOARD` under, which is the one number in this file saying how far the
surface stands from where it is held.

## What it does not do

- **The surface is not lit from beneath.** A lamp below it is behind it
  from the room: the lambert on the face you can see is negative and the
  engine returns nothing on a negative lambert. Light coming up through the
  surface itself is an engine change and is not in this.
- **Nothing is reflected in the water.** What the pool gives back is still
  the fill and a share of the sun, per the engine's own water shader.
- **The lamps do not cast.** Two lamps in the building may, and these are
  not them.

## A photograph of a night pool, 2026-11-28

Jake sent one and asked for the baths to look like it, the tub as well,
"including spectral rays". The photograph is a pool lit only from inside its
own walls in a room that is otherwise black, with a white blue star standing
over every lamp. Asked which of the two readings of "spectral" he meant, he
said the one in the photograph: white blue, not a rainbow. Asked how dark
the room should go when you still have to walk about in it, he said as dark
as the photograph and let the water light the floor.

**What was already here.** Most of the lighting. This spec put lamps in the
basin walls in 2026-11-15 and gave the room its own dimmed fill so the pool
would read as the light in it. What it did not have was the dark, the
colour, or the rays.

**The room goes to eleven per cent of the building's fill**, from eighteen,
and the sconces reach 2.9 rather than 3.2. What lights the floor is the
water.

The first pass went to three, which is the photograph, and Jake looked at
it: the darkness is pretty cool, i love it, but i'd also like to see more of
a room and less of a cave. Shown four fills he picked the one where the
ceiling fins, the dado and the sauna door all read and the pool is still the
brightest thing by a long way. The reference is a photograph of a pool; this
is a room somebody walks through.

The sconces keep their brightness and lose reach. Taking `LAMP_LIT` down to
0.20 broke
`behind::tests::its_lamps_are_the_faintest_and_coolest_in_the_building`,
since spec 0011 makes the space behind the wall the faintest light in this
building on purpose, at 0.42, and that is what the room is for.

**The water goes blue and gets its own name.** `aim::WATER` was the pool's
and the fountain's both, which was two questions sharing one number because
the answers happened to agree. A sheet falling off a shelf in a lit room and
a body of water lit from inside its own walls are not the same question, so
the pool took `aim::POOL_WATER` and left the pour where it was.

**And calmer.** The engine's chop bends the normal hard enough that at its
default of 0.45, lit only from below, the surface came back as dark marbled
swirls with the floor lost under them. The floor read through the water is
the strongest thing in the photograph.

**The rays are built, because nothing could draw them.** The engine has no
flare, no billboard, no sprite and no bloom. What draws is a cross of two
quads, each two sided, wearing a picture whose alpha is the star: flat on
from the long walls, edge on from the ends, where the other quad takes over.
One quad alone vanishes when you stand at the deep end, which is half the
room. They needed the engine's spec 0105 widened to let a textured surface
glow, since every face of a ray points away from the lamp inside it.

**And a ray is sized by how head on it is.** Jake, reading the reference
again: the rays decrease from right to left based on angle. They do, and it
is the one thing in that photograph that is not a property of the fitting.
Three lamps in one wall, one camera, and the stars shrink the further round
from square each one is, because a lamp set in a wall throws across the
water. Squared, since straight `dot` leaves a lamp forty five degrees off at
seven tenths, which beside its neighbour at nine tenths is a difference
nobody sees.

Not to nought, though. There is still a lamp burning down there and the
water over it is still lit, so a third of the flare survives being seen edge
on. The tub keeps a good deal more than that: its water is 0.30 deep in a
tub 2.2 across, so from standing height the eye is under twenty degrees
above either of its lamps and the pool's floor would have both of its rays
at their minimum from every view of the room there is.

**The tub gets all of it.** It had no light of its own at all, and once the
room went dark round it, the thing you climb into was a black box of black
water six metres from a lit pool.

## Acceptance criteria

- The baths are drawn with the pool lit from inside it. — `tests::the_baths_are_drawn`
- And every lens is under the water by the margin the surface moves. — `spa::tests::every_pool_light_is_under_the_water`
- The tub's lights are under its water and inside its shell. — `spa::tests::every_tub_light_is_under_the_water_and_inside_the_shell`
- The tub and the pool hold the same water, and it is blue. — `spa::tests::the_tub_and_the_pool_hold_the_same_water`
- A ray is biggest from where its lamp points and shrinks as you walk round it. — `spa::tests::a_ray_shrinks_as_you_walk_round_its_lamp`
- Nothing in the room moved but the water and the basin. — the same reference, which is the only picture that changed.

### Verified by hand

- The lens reads as a light set into the wall rather than a sticker on it.
  — run the arcade, go down to the baths and stand at the long side.
