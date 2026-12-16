# 0298 Valhalla is its own ball

**Status:** implemented
**Date:** 2026-12-15

## Goal

Jake, after a clip of the steading came back wrong a third time: *maybe a
solution could be a bit of a redesign, make valhalla its own sphere,
planet, far above the world below but self consistent. brainstorm idea*,
and then, having seen the drawing-only half: *keep going on making vahalla
a globe, it might not work but what's there isn't ideal either*.

## Behavior

**A ball of a hundred and sixty metres, carried on the big one.**

`valhalla::BALL` is the radius. `crown` is the one point that does not
move, and it is the bridge's landing: the bridge arrives flat and level
there whatever this ball does, so the landing is where the two agree.
`core` is `BALL` below the crown, `domed` maps the flat plan onto the
little ball the way `world::placed` maps it onto the big one, and
`leaning` is the turn that goes with it. All four are flat; `rides` and
`rides_from` are what put the result on the big world, through
`bridge::rides_on_top`, which has not changed.

`world::onto` and `world::off` are `placed` and `flattened` with the
radius handed in, and `world::ball_mesh` is `ground_mesh` the same way.
Three functions generalised rather than copied, because two spheres
written out twice is the fault this building keeps finding.

**A building is rigid and the ground under it is not.**

That is the whole of `rides_from`. Bend each of a building's boxes about
its own middle and the building stops being one thing: the hall is twenty
four metres long, so tangent at its middle its gables fly 0.45 of a metre
and its posts float by the same amount. So a building takes one point,
sits tangent there, and everything in it keeps the place it always had
relative to that point. `sits` is that point: the building's middle, set
into the ball by `set_into`, which is half of what the ends would
otherwise fly by, so it straddles rather than perches.

The ground is the opposite and wants each piece on its own, which is what
makes it a curve rather than a lid. That is `rides`, where the anchor is
the thing itself, and `ground_tiles` is what gives it pieces to use.

**The hall's floor is laid to the ground and not to the hall.**

The one exception, and it is a door. Half a metre of fly at the gable
plus the hall's own step is a threshold of 0.46 against a `walk::STEP` of
0.42, and the walk measured it: you got to the door and stopped. Laid in
pieces the floor follows the ball and the step at the door is the step the
hall always had. The walls still meet it, because half the sag down puts
their feet below the floor's top rather than above it.

**What stops you comes from the same arithmetic as what you see.**

`solid_anchored` carries the anchor beside each box and `solid_turned`
rides them through `rides_from`. Before this the boxes were carried one
way and the meshes another, which is a floor you fall through.

**The walk needed nothing.** `world::walked` takes its frame from the box
under your feet, which is Jake's own rule from 2026-11-29, so a leaning
box is a leaning walk without being told. Only the eye had to learn:
`Arcade::turned` asks `valhalla::up_at` first, which answers for anything
within `HOLDS_UP_TO` of this ball's own ground and `None` everywhere else.

## What it is not

The join at the landing is a seam. The bridge is carried rigidly and this
ball is not, so the landing's far edge stands about fifteen centimetres
proud of the ground beside it. That is a step and it reads as a stone
platform's edge, so it stays until it does not.

The radius is a placeholder. A hundred and sixty is small enough to read
as a little planet from the air and is the number every constant above was
measured against; nobody has stood on it yet and said so.
