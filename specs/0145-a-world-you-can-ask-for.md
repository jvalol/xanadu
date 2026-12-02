# 0145 A world you can ask for

**Status:** implemented
**Date:** 2026-12-02

## Goal

The ground is cut from a seed you can name, and the planet is whatever size
you ask for.

## Why there is anything to fix

Spec 0141 cut the terrain from two constants and spec 0136 set the world's
size with a third. All three were edits to source, which is a rebuild to see
another world and a rebuild to put this one back.

Jake: *the terrain should be randomized with an optional seed parameter, and
the radius of the planet should be configurable with a parameter as well.*

## Behavior

**`--seed <n>` says which world.** A number, or a word, which is hashed: a
word is as good a seed and easier to say. `--seed random` picks one off the
clock and prints it on stderr, because a random world you cannot ask for again
is a world you can only look at once.

**`land::SOWN` is what it was**, and `land::damp` is still exactly the second
constant spec 0141 cut this world with. Every picture taken of this world is
still of this world. The first build derived the damp seed afresh and moved
the terrain under the default, which `the_sea_carries_the_cloud_and_the_desert_does_not`
caught.

**`--radius <metres>` says how big.** A radius at the command line, because a
radius is what anybody looking at a planet means. `world::AROUND` stays the
default and stays a lap, because a lap you can run in four minutes is the
reason the number is 2000 and a radius is not a reason for anything.

**Both are read once and kept**, the way `world::round` is. They are asked
inside every placement in the building and inside noise that is read a few
million times while the sky's pictures are drawn.

**The home cap is held to a quarter turn.** `land::homed` makes the cap the
field's reach in radians, which on a small enough world is the whole sphere:
the band outside it is as wide again, so past a quarter turn the cap and its
surround are the world and there is nowhere else to be. At the default radius
the field reaches 28.8 degrees and this clamp is nowhere near.

**What another seed does not keep.** `land::SEA` is a fixed height, so how
much of a world is water is whatever that seed's noise puts under it. The
default world is two thirds water; seed 7 is mostly land. That is the noise
and not a fault, and `the_world_is_mostly_water` holds of the default seed
alone.

## Acceptance criteria

- Two seeds are two
  grounds, and one seed is one. — `land::tests::another_seed_is_another_world`
- The home cap is a share of the world and not a
  size. — `land::tests::the_home_cap_is_held_to_a_quarter_turn`
- The help names every option the arcade
  reads. — `tests::the_help_names_every_option_the_arcade_takes`

### Verified by hand

- **`--seed 7` and `--seed xanadu` from a ring**, which are two worlds.
- **`--radius 120`**, which is a globe with the arcade standing on the top of
  it.

## Out of scope

**A seed for anything but the ground.** The sky's own noise, the trees and
the weather keep their own constants. The clouds move with the terrain because
they read it, per spec 0142, and not because they share a seed.

**Making every radius a good one.** `field::GROUND_REACH` is a hundred and
sixty metres whatever the world is, so a small world is mostly garden and a
large one has the building on a plain. The clamp keeps a small world from
being nothing but garden; it does not make it a world worth walking.

**The picture suite.** Every picture in it is of the default seed at the
default radius, which is what makes them comparable.
