# 0137 A sky on the world

**Status:** implemented
**Date:** 2026-12-01

## Goal

From far enough out the clouds lie on the planet and space is behind it,
rather than the planet floating in the middle of a sky that goes on for
ever in every direction.

## Why there is anything to fix

Jake, from 1283 metres up with the whole globe in frame, which is
`./stand far`:

> the clouds at this distance have clear seams and the bottom of the
> screen shot looks like a drain or a black hole or something. also, at
> this distance the clouds should be a layer of atmosphere over the globe,
> not a universal background

Two faults and they are one fault.

**The deck is hung on your eye.** `garden::deck_scale` scales it by
`field::sees`, so the further you can see the bigger it is, and at this
height it is a sphere with the whole planet inside it. Everything you can
see is inside the weather. There is no outside.

**And the drain is that sphere's own far side.** Spec 0136 maps the sky's
picture on as a disc: straight up is the middle of it and the angle down
from there is the radius. The honest part of that map reaches 154 degrees
down, which is the limb from four hundred metres, and past that it is a run
to the picture's edge that stretches badly. At 1283 metres the limb is 78.5
degrees below level, so the sky runs to 168.5 degrees and the last fourteen
of those are that run: 473 times stretched, converging on the point
straight below you. Which is a drain.

Raising the honest part does not pay. Conformal to 168 degrees wants a
fifth of the spread there is, which halves the cloud resolution everywhere
for a band nobody sees except from out here.

## Behavior

**The clouds are a shell on the world.** A sphere concentric with
`world::middle()` at `radius() + DECK_UP`, built once rather than scaled to
your eye every frame. From the ground you are inside it and it is the same
cloud overhead. From out here it is weather lying on the globe with its
edge at the limb, which is what an atmosphere looks like.

**Two sided**, since you are inside it on the ground and outside it from
the air, and the engine culls back faces.

**The map's nadir goes to the far side of the planet.** The disc is
centred on the world's own pole, which is the zenith over the arcade, so
the stretched part of it is the sky over the antipode. From the ground that
is under your feet and from out here the planet is in front of it. The
drain has nowhere to be.

**And the weather turns with the shell** rather than sliding across a
picture, which is what weather does on a planet.

**Space is behind it.** The backdrop stays hung on the eye, since something
has to cover every direction, and what it carries changes with how high you
are: the day's own sky at the bottom of the air and `res/art/stars.jpg`
past the top of it. Jake chose black and stars.

**The flat world keeps the dome it has.** A shell concentric with a world
that has no middle is nothing, so `world::round()` picks between them the
way it picks the ground's own mesh. That is also what keeps every flat
picture in the suite where it is: not one was re-blessed.

## The map the shell wanted turned out to be no map, 2026-12-01

What follows is the record of why the disc was chosen and is kept because
the reasoning still holds about discs. It is not what the shell does any
more: spec 0138 took the map away. From a ring you can look at the point
every meridian converges on, and Jake did. See that spec for what replaced
it.

## The map the shell wants is not the dome's

Laid on with `disc_at`, which is conformal, the shell drew four clouds and
no sky. Conformal spends its radius as `sec(down / 2)` squared, twenty
times over by the far side, so a feature of fixed size in the picture is
twenty times smaller in metres out there, and almost the whole picture goes
on the half of the world nobody is standing on. From the arcade the entire
visible sky is the inner 3.4 per cent of the radius.

`shell_at` is the Lambert azimuthal equal-area projection, `0.5 sin(down /
2)`: one texel is one patch of shell wherever it falls. The visible sky from
the arcade is the inner 28 per cent of the picture instead, a finest cell is
about two metres of cloud and the coarsest about sixty.

**What it gives up is shape rather than size**, which is the trade a deck
wants and a backdrop does not: round at the pole, twice as tall as wide a
quarter of the way round the world, and combed at the antipode. The dome
keeps `disc_at`, being a backdrop you stand in the middle of.

## What it costs

The shell is 128 by 64 and built once, where the dome was 48 by 40 and
written over every frame. The biggest mesh this game was rebuilding stops
being rebuilt.

## Acceptance criteria

- The shell's cover closes at a whole turn and each of its poles is one
  value, so there is no point for it to drain
  at. — `garden::tests::the_shell_s_cover_has_no_point_to_drain_at`
- It stands `DECK_UP` over the ground and carries both sides, since you are
  under it on the ground and over it from the
  air. — `garden::tests::the_shell_stands_over_the_ground_on_both_sides`
- The air runs out as you climb, and a flat world has no shell to be above.
  — `garden::tests::the_air_runs_out_as_you_climb`
- The air is layers, named and in order, with the cloud inside the lowest of
  them, and what it has of itself at a height is one curve with no step
  anywhere in
  it. — `garden::tests::the_air_is_layers_with_no_step_between_them`
- And it is one sphere at its own top, with one side, and the eye is never
  inside it. — `garden::tests::the_air_is_one_sphere_at_its_own_top`

### Verified by hand

- **`./stand far`**, which is the frame this spec was written from: the
  globe under its own weather with space behind it, where it had been a
  planet adrift in a sky that went on for ever.
- **Looking up from the garden**, which is the one that nearly went wrong:
  the first shell had four clouds on it because the map was the dome's.
- **The planet's rim from `./stand far`**, where the air was four rings
  before it was nine shells a layer.
- **The limb from a ring**, `./orbit`, where the shells could be counted
  before the engine's spec 0122 took them out.

## The air itself, 2026-12-01

The air is one sphere at its own top, drawn with the engine's spec 0122:
the depth at a pixel is the integral along that pixel's own ray, so across
the face of the planet it is a thin haze, which is what distance through
air does to a colour and is what makes a planet look far away, and at the
limb it is the long way through. The rim comes out of the geometry rather
than out of a term.

**It was thirty-six shells, and that is what you could count.** Each was
two sided and carried a share of the column in its alpha, drawn on the
engine's spec 0120 `slant`, which deepened a surface by how edge-on you
caught it. A shell contributes nothing outside the radius where a ray
grazes it and its whole depth just inside, so every one of them drew its
own arc at the limb: Jake, riding the ring, said the air was banded.
Finer shells cost 76 microseconds each against a frame's 8.33
milliseconds, so there was no count that hid them. The engine walks the
column itself now, and what this game hands it is where the air is and a
picture of what the air is like at a height.

**And it is layers, because Jake asked for them**: *there should be a
stratosphere, a lithosphere, all the layers of atmosphere*. Four, named,
outermost first, each with its own tint and thickness. The lithosphere is
the ground, which is drawn already and is the thing all of this is wrapped
round.

**The heights are a lie, like the moon's size.** Earth's layers against its
radius are 0.002, 0.008, 0.013 and 0.094, which on a world 318 metres
through would be half a metre, two, four and thirty: an atmosphere you
could not see from outside and could not stand in. These are spread so that
each reads as its own band at the limb, and the lowest is the one the cloud
shell sits in, which is what makes the cloud weather rather than a ring
round a planet.

**So is the falloff.** Air thins by a factor of e every scale height and is
still there far above anything anybody calls a top; that profile on these
heights puts the whole column in a band a few pixels wide and there is
nothing to see. It thins as a power of the height left instead, which ends
at nothing exactly where the air does, and the power is picked to let the
upper layers read rather than to match a sounding.

**A thickness a layer is four hard rings.** The first build painted a target
round the planet: each layer began at its own share and faded to nothing at
its own top, so every boundary was a step, and the outermost was a dark band
with an edge against space. A layer is a colour and a height now and nothing
else. How much air there is at a height is one curve from the ground to the
top, and the shells are thirty-six samples of it spread evenly up the whole
column rather than nine a layer. A layer has no business saying how finely
the air is cut, and while it did, the slab a shell stood for jumped at every
boundary as well.

**Its colour runs the same way.** A tint that held across a layer and
changed at its edge is the same ring in hue rather than in weight, so a
shell takes its layer's own tint at the top and the one below's at the
bottom. The two sides of a boundary then agree about the colour there, and
the named colours are the landmarks of one gradient.

**And it is written large in the picture, because the picture is eight
bits.** This is thin air: five thousandths of a shell at the ground and half
of one at the top. Written straight that is a 1 and a 0 out of 255, so most
of the column rounded away to nothing and what was left was a handful of
hard steps, which is most of why the first build read as rings at all. The
alpha is scaled against the densest shell and the instance divides it back
out.

**One mesh and one push, with a picture to tell them apart.** An instance
carries one colour and these are thirty-six, so the tint and the thickness
go in a texture a texel wide apiece and the mesh's own uv picks the texel.
That is not only tidiness: the engine's spec 0018 draws a translucent
shape's far side and then its near side, which orders a shape against
itself, and between two shapes there is no order at all. Thirty-six shells
as one shape are ordered; as thirty-six pushes they would be a lottery.

**Which is also why the stars are opaque.** Drawn see-through they went
into the same bracket as the air and the batch map handed them over last,
painting flat black over the rim. Opaque and see-through are ordered, and
that is the one ordering this engine promises, so the stars go in the first
pass and the air blends over them however the batches fall. The planet wins
against them either way: drawn first it is overdrawn by the nearer surface
that writes depth, and drawn second it fails the test against it. They give
off their own colour, per the engine's spec 0105, so that no lamp and no
terminator reaches a star.

**What it costs is the crossing**, an opaque thing not being able to fade
into what is behind it. `aloft` and `starlit` are two bands back to back
meeting at black, so the day's colour goes out before a star is lit rather
than being swapped for one.

## Out of scope

**A rim of the air's own colour.** What the column comes to is the colours
the air has along it, weighted by how much air there is at each height, so
it cannot glow at its edge in a colour it does not have. Air does not want
that; a force field would.

**Weather that differs across the world.** One cover for the whole shell,
as now. A planet with its own fronts is a different spec.
