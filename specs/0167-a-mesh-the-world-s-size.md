# 0167 A mesh the world's size

**Status:** implemented
**Date:** 2026-12-04

## Goal

How finely the ground is drawn comes off how big the world is, so that a
landform is more than a few triangles across on a world where a landform is
small against the planet.

## Why there is anything to build

Spec 0166 gave the ground height and the field is right: belts that run,
plains between them, summits over seven kilometres. The first shot of it came
back a smooth green dome.

Nothing was wrong with the field. `world::SEGMENTS` and `world::RINGS` were
480 and 240 whatever size the world is, and they were reasoned for a world
`world::AROUND` metres round, where 480 is a cell four metres across and the
horizon on foot gets nine segments it did not ask for. The same two numbers on
`--radius 213451` are a quad of 2,794 metres. A belt 30 kilometres wide is ten
triangles, and ten triangles with smooth normals is a dune however the field
under them is shaped.

The same ceiling is already written into 0166 twice over, under other names:
`HILL_ROLLS` stops at 192 cells because *a feature under three quads is a
feature it cannot draw*, and `CLIFF` draws the colour of a cliff because no
face can be steeper than one quad's rise. Both are this.

## Behavior

**`world::rings` is off the radius.** `PI * radius / QUAD_WANTS`, rounded up
and clamped, and `world::segments` is twice it so a quad near the waist is
about square. Both were `pub const` and are functions now; `land::quad`, the
two sphere builds and one test are every place that read them.

**`QUAD_WANTS` is 900 metres, and it is about landforms.** Spec 0166 draws
belts about 30 kilometres wide. Thirty triangles across a massif is a
ridgeline with spurs on it, and thirty into thirty kilometres is this.

**`RINGS_MOST` is 720, and it is about the frame.** Measured on this world and
not reasoned: 10.4 million triangles, 4.79 milliseconds of work and 7.25 at
the ninety-fifth against spec 0153's budget of 8.33, and 443 megabytes
resident against 389. From the garden, which is the heaviest frame in the
building, 6.37 at the ninety-fifth against 5.75 before, for 37.7 million
triangles against 9.4.

**Two numbers and not one written twice.** They agree on Jake's world, which
is exactly when a single number looks like the right idea. They are answers to
different questions: one is how fine the ground wants to be and the other is
how fine the frame can pay for, and a world between 69 and 213 kilometres in
radius is where they come apart. Either changing must not move the other.

**`RINGS_LEAST` is the old 240**, so a world the size `AROUND` names is drawn
exactly as it was. The crossover is a radius of 68.8 kilometres.

**The rule is a function of a radius rather than of this world.**
`world::rings_for` takes the radius and `world::rings` passes it this one's.
`radius` is read once off the command line and a test process has no command
line, so a rule asked only about the world it is running on is a constant with
arithmetic in front of it.

## Acceptance criteria

- A world `AROUND` metres round is drawn as it always was, Jake's is at the
  ceiling, one between them gets the quad it asked for, and no world asks for
  anything outside the two. — `world::tests::a_bigger_world_is_drawn_more_finely`

Its control has been run: the ceiling taken off the clamp, Jake's world asks
for 745 rings and the test says so.

### Verified by hand

- The same massif at both counts, from the pole side. — `./stand -6183 6347
  -45045 6348 -7.8 -26.0 1500 --seed 123124 --radius 213451 --day 2000
  --clouds cumulus`. At 240 rings a dome of 1.29 million triangles; at 720 a
  crest with spurs and a second summit, at 10.5 million.
- The garden, where the cost is. — `./stand 0 2 0 3.5 20 8 1500 --seed 123124
  --radius 213451 --day 2000`.

## Out of scope

**A mountain is still smooth.** 931 metres a quad is a belt in thirty
triangles, not a crag in three. The field has nothing finer than 192 cells to
give it either, seven kilometres here, so both would have to move together.

**Nothing follows the mesh but the ground.** The trees, the horizon and the
field's own scatter are placed on the ball as they were.

**A patch near the eye.** The honest answer to detail you can walk up to is a
mesh that follows the player at its own resolution rather than a finer ball,
and nothing here is that. The ceiling is where it is because a ball pays for
its far side as well as the part you are looking at.
