# 0141 A world of more than one ground

**Status:** implemented
**Date:** 2026-12-02

## Goal

The planet has oceans, coasts, grassland, forest, desert and an ice cap, and
what you walk on is what you flew over.

## Why there is anything to fix

The ball was the garden's own grass tiled over the whole of it. Every vertex
of `world::ground_mesh` carries a count of four metre tiles and one picture of
turf fills them, so the planet was green at every point by construction.

From the ground that was invisible, the ground being a garden. From a ring it
was the whole picture. Jake, from a ring: *there's very little water so how
could there be clouds. from this height it's obvious different terrains are
missing. Oceans, deserts, etc.*

The first half of that is the argument. Cloud comes off water, so a world with
no sea has no business being overcast, and spec 0140's cover was rolled out of
noise with nothing underneath it to answer to.

## Behavior

**One function says what is at a place.** `land::at` takes the direction out
from `world::middle` and gives a kind. It is the only thing in xanadu that
knows, and both scales the world is drawn at read it.

**Two readings and not two maps.** The world is looked at from a ring, where
it is continents, and from a metre up, where it is four metres of grass. No
one picture serves both: the grain of the turf over a ball two kilometres
round is sixty thousand texels, so there will always be two draws of it. What
there is not is two answers. The walked ground and the flown-over world are
the same triangles.

**Noise in three dimensions, as the clouds are.** A picture laid on a ball as
a disc takes its whole rim to one point, which spec 0138 found as a comb at
the pole. Asked of a direction there is no such point, the map closes at its
own seam and each pole is a point of the field rather than a scar.

**The coarsest two octaves and no finer.** Six cells round a ball two
kilometres round is a feature a third of a kilometre across, which is a
continent here. The third octave is eighty metres and at a quarter of the
weight it still chips every coast into islands: what that drew was dark flecks
scattered over the sea rather than land with a shape.

**Height and damp are two fields and not one.** A desert is high and dry and a
marsh is low and wet, so one field read twice gives a world where every
lowland is a swamp.

**The building's own cap is land, whatever the noise says.** The field reaches
a hundred and sixty metres, which on this world is a cap twenty-nine degrees
across, and everything ever built in xanadu stands inside it. `land::homed`
lifts the height above the waterline there and pulls the damp to the middle of
its range, over a band as wide again so the garden runs out into whatever the
world has rather than ending at a wall of sea.

**The ice is at the far pole and not at both.** `world::middle` puts the
origin on the axis, so the building stands at ninety degrees north: a cap
measured off latitude alone puts a lid of ice on the arcade, and the first
build of this did. One pole is the garden and the other is the ice, which is a
place to go.

**And the ice is asked before the sea**, because a frozen ocean is still ice.
That is what the arctic is, and reading the water out from under it leaves a
cap with holes of open sea through it.

**The ball is cut into one mesh a kind.** A kind needs its own picture as well
as its own colour and a picture is per draw, so the ball is six draws against
a frame that already makes thirteen hundred. The kind is read at the middle of
each triangle and not at a corner, a corner being shared by six triangles and
sitting on whatever boundary runs through it.

**Four pictures for six kinds.** A forest is grass in a darker green and a
desert is a shore in a drier one. What tells them apart at a hundred metres is
the colour, and the colour is per draw. The grass is `aim::FIELD_GROUND`
itself rather than a colour of its own, or the world changes shade as you
land.

**The ball is denser than the horizon asked for.** A triangle is now the
smallest piece of world there can be, so the edge of the sea is a staircase of
them. The horizon wants three segments across the thirty-one metres you can
see from the ground; the coast wants a cell small enough to disappear from a
ring. Four hundred and eighty is the second of those and the horizon gets nine
segments it did not ask for. Measured at nine hundred metres out: the GPU goes
from 3.24 ms to 3.58 of a 120 Hz frame's 8.33, and the frame from 1,144,729
triangles to 1,355,690.

## Acceptance criteria

- The building's whole cap is ground you can stand
  on. — `land::tests::the_building_stands_on_land`
- The garden's pole is not ice and the far one
  is. — `land::tests::the_garden_s_own_pole_is_not_ice`
- The world has all six grounds on
  it. — `land::tests::the_world_has_more_than_one_ground_in_it`
- And enough of it is water to make weather
  over. — `land::tests::the_world_is_mostly_water`
- The map closes on itself, having no seam to
  close. — `land::tests::the_map_has_no_seam`

### Verified by hand

- **The globe from a ring with a clear sky**, which is where there was no sea.
- **The garden from a hundred metres up**, where the home cap runs out into
  water at the horizon.

## Out of scope

**Relief.** The ball is a ball: height decides what is at a place and not how
high it stands. A displaced sphere wants the walk and the colliders to follow
it, which is spec 0136's own ground all over again.

**Water that behaves like water.** The ocean is a picture on the ball, not
spec 0075's surface, and you can walk on it.

**What grows where.** `field::sown` scatters its trees by position alone, so
it would plant a forest in the sea if the sea were ever near enough to draw.

**Cloud that answers the sea.** The field is here and spec 0140's cover does
not read it yet, which is the half of Jake's argument this spec sets up rather
than finishes.
