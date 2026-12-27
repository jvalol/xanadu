# 0359 The fires are bodies

**Status:** implemented
**Date:** 2026-12-26

## Goal

Jake, on the three cones in the chess room: *flames should get as much
attention as the clouds did. Volumetric, alive, flowing naturally,
thermodynamically accurate.*

## What was wrong

Every fire in this building was `cellar::flames`: three cone meshes of a
colour picked by eye, leaning a little as the clock moved. Spec 0007 built it
and spec 0358 reused it for the chess room on the argument that the building
should have one account of what a fire is. It was the right argument about
the wrong account.

## Behavior

**The engine's fire, from blitzkit spec 0166.** `Scene::push_flame` takes how
wide the burning bed is and how many kilowatts it gives, and marches a body:
the height, the puffing, the temperature at a height and the colour of that
temperature all come out of correlations measured on real fires.

**Every hearth uses it.** The chess room's, at 0.28 m and 20 kW, which stands
half a metre; the cellar's, at 0.5 m and 120 kW, which stands a metre and fills
the surround of spec 0007; and each of the six cabins', at 0.38 m and 40 kW on
the bed of coals. Each is a bed with a fire standing on top of it rather than a
fire rising out of the floor beside it.

**And the hall's trench is one of them.** Sixteen metres of fire was sixty-six
cone meshes, placed by `valhalla::flame_sits` closer together than the
narrowest of them was wide so that no two left a gap, which is a drawing of
what a fire does rather than a fire. It is one fire now: 0.7 m across the bed,
14.7 m along it, 330 kW, which stands a metre. Blitzkit spec 0166 grew a length
for it, so the engine marches a body round the line the trench runs along
rather than round a point, and a fire with no length is drawn exactly as it was.

**And wood on it, because a fire has to be burning something.** Jake, on the
first clip: *there's no logs or coals either.* The coals were there and under
an opaque fire; the wood was not there at all, so what stood in the trench was
a flame coming out of a floor. `valhalla::wood` lays a row of them the length
of the bed, derived off the bed rather than counted, each one its own length,
place and turn off square, charred where the flame has left it and glowing
where the flame is on it. The fire stands on top of them and not on the coals,
which is `chess::burns`'s rule at sixteen metres: a fire whose base is under
its own fuel has its root hidden and its flames coming up beside the logs.

**Split billets and lumps, not turnings.** Jake, on the next clip:
*the logs are too smooth and cylindrical, logs have knots and twists,
they'd also be charred here. the embers look like glowing coins.* Both
were `cellar::peg_mesh`, which is a profile swept round an axis, and
the only shape a sweep can carry is a ring: every section of what
comes out is a circle, so a log is a dowel and a coal squashed flat is
a coin. These are surfaces whose radius reads the way round as well as
the way along. A log has two deep faces where the axe went and the
bark round the back of them, the faces wind as they run, and three
knots stand out of it. A cinder is a nugget of seven facets.

And both are shaded flat, by `garden::faceted`, which is the half that
makes the rest show: averaged normals draw a ten sided prism as the
cylinder it approximates, so the first build of this had the faces,
the knots and the flutes all in it and stayed a dowel.

**And charred, in a colour of their own.** Charcoal reflects a few per
cent of what falls on it. Three lamps a metre away are enough that a
sixteenth comes back as bright salmon, which is what the first row of
these looked like, so `valhalla::CHARRED` is darker than `aim::COAL`
by a factor of three and the glow lerped on top of it is a tenth
rather than two thirds. It is a constant here rather than in `aim`
because that file is under the signature and a palette entry is not
worth a ceremony. No highlight at all, either: `DULL` only makes a
bright highlight small, and a small bright one sliding along something
round is a bead of plastic.

**They are lit and not plain.** A flat colour on a cylinder is a lozenge. The
chess room's three are small enough that nobody minds; a metre and a third of
one lying in the open reads as cardboard, and the round of it has to be in the
shading. A colour over one glows with no light on it, which is what the hot
ones are.

**330 kW because the flame is a metre.** The power is the one number here
picked by eye, everything else following from it and the bed, and a metre is a
fire you see the length of a hall standing well under the ties at 3.05. The
reach of air across a trench is its width and not its length, which is what
`flame::pan_of` says, so the kilowatts is the heat the trench gives rather than
a number bent to make the correlation come out.

**A cabin's burns out of its own floor.** The village stands a hundred metres
round the curve of the world from the building, so what is up in a cabin is
about a degree and a half off what is up in the hall. A fire is pushed with the
way out of the ground under it, which `village::rides` already works out for
everything else in the village, and the engine marches it against that rather
than against the world's own up.

**The firebox got deeper for it.** The chess room's was 0.26 m front to back,
which is shallower than the box a half metre flame is marched in: the fire
would have stood out past the jambs. It is 0.46 now, with the breast standing
0.56 out of the wall, which is also a truer fireplace.

## Acceptance criteria

- The fire burns inside the firebox, which is deep enough to hold the box the
  engine marches it in.
  `chess::tests::the_firebox_holds_the_fire_that_is_marched_in_it`
- Every cabin's hearth holds its own, the cabins not all being the same size.
  `cabin::tests::every_hearth_holds_the_fire_that_is_marched_in_it`
- Every log and the foot of the flames is inside the firebox.
  `chess::tests::the_fire_is_in_the_firebox`
- What burns in the hall stands on the coals and nowhere else, both ends and
  both sides. `valhalla::tests::the_fire_is_on_the_coals_and_nowhere_else`
- The trench stands a metre, which is under the ties.
  `valhalla::tests::the_trench_stands_a_metre`
- Every log lies in the trench, on the coals and inside the stones round them,
  however far off square it was thrown.
  `valhalla::tests::the_wood_lies_in_the_trench`
- The trench reads broadside, which is the angle a long flame's shape shows
  from and the room shot does not. `tests::the_hall_trench_is_drawn`
- Nothing in the trench has a circle for a section, which is all a lathe can
  make. `valhalla::tests::nothing_in_the_trench_is_turned`
- Everything a ring of stones holds is inside the stones: the bed, the cinders
  on it and the wood crossed over them.
  `valhalla::tests::a_ring_holds_everything_that_burns_in_it`
- The lane's fire stays under the pot that hangs over it, and the yard's comes
  up to a standing chest. `valhalla::tests::a_ring_fire_is_the_size_of_its_job`
- The yard's fire reads as a campfire and not as a flame out of the ground.
  `tests::the_yard_fire_is_drawn`

## What this does not do

**The two yard fires still burn cones.** Three each, by `valhalla::flame_sits`
on a ring of stones: one in the lane of spec 0067 and one outside the hall.
They are round fires of about half a metre and the engine would draw them, but
nobody has asked and they are not the hearth. The candles everywhere are the
same mesh at a smaller size, and a candle is right as a cone.

**`valhalla::FLAMES` and `FLAME_APART` are gone.** Nothing counts the cones
along the trench any more, so the count derived from the spacing and the test
that held the two together went with them. `FLAME_WIDE`, `FLAME_SMALL`,
`FLAME_GROWS` and `flame_sits` stay, which is what the two rings place their
own by.

**A trench is not fed evenly down its length, and the engine says so.** The
root of a flame is steady, which over half a metre of hearth is right and over
fifteen metres draws a bar of light. Blitzkit's field reads where the wood is
along a fire's length and drops what is fed least to two fifths of what is fed
most, lower and narrower both, so the trench has bright stretches and low ones
with the coals showing between them. It stands still, being the wood rather
than the flame.

**And its tongues stand up rather than lying over.** Jake, on the second
clip: *the tops of the flames veer sharp right.* A plume opens as it rises
and blitzkit reads its field at a place divided by how far it has opened,
which along sixteen metres of trench raked the whole pattern out from the
middle, by more the further out it was. Seven metres out that is a flame
lying nearly flat. Blitzkit 0166 opens across a fire now and not along it.

**And nothing of it touches the wall of its box.** The first clip had straight
diagonal edges across the top of the flame, which is the box: at sixteen
metres a tongue reaching the ceiling of it is cut on a line you can see a
hall's length away. Blitzkit 0166 fades the field out before the wall now.

**`cellar::flames` is gone, and `aim::FIRE` with it.** Nothing drew the three
cones any more once the cabins stopped, so the function, `cabin::flame_at`
which placed them, and the colour they were painted all went. That last one
unsigns `aim.rs`.

**A fire still lights nothing.** The lamp in the hearth is the game's, as it
was: `cellar::FIRE_COLOUR` at `FIRE_LIT` times the flicker, placed beside the
fire rather than read out of it.

## 2026-12-26: the two yard fires

Jake: *make the yard fire rings real fires too.* The lane's and the one
outside the hall's door were three cone meshes each, written out twice with
different numbers, and every fault he had already found in the trench was
sitting in both of them. One function draws both now, `burn_a_ring`, taking a
middle, a width, a power and the caller's own ride onto the globe, and it lays
the same four things the trench lays: a dark bed, cinders on it, wood, and one
marched flame on the wood.

**The wood is crossed and not laid in a row.** A trench is fed along its
length. A campfire is built: three billets over each other at a third of a
turn apart, each a little higher than the last. Laid parallel on a round bed
they read as a pallet.

**The two fires are not the same size, because they are not for the same
thing.** The yard's is one you stand round and it comes up to the chest of the
man tending it, which at a bed a metre across is 240 kW. The lane's has a pot
hanging over it at 1.15 with an underside at 0.76, and at the yard's power the
first picture of it was a black mushroom: a cooking fire that had swallowed
its own pot. At 110 kW the flame licks the pot, which is what the tripod is
for. The soot is one number for both, since nothing has said the two differ.

**Spec 0067's daylight damping came out with the cones.** It existed because a
colour pushed past one in two channels is white, and at noon that was a hole
in the lane. A marched fire is not a pushed colour, and photographed at noon
under a fair sky it is an orange flame against a blue sky. `sky::firelight`,
`aim::HEARTH_FIRE` and the test under them are gone, which unsigns `aim.rs`
for the second time in this spec.

**The cone mesh is gone too**, with `valhalla::flame_mesh`, `flame_sits`,
`FLAME_WIDE`, `FLAME_SMALL`, `FLAME_GROWS` and both `RING_FLAMES`. Nothing in
the building draws a flame as a mesh now.
