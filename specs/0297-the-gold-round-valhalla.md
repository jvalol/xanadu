# 0297 The gold round Valhalla

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake: *surround it with godly glowing gold clouds, give the aura of
absolute peace and perfection, glory, etc.*

## Behavior

**Its own cloud and not the weather's.** The sky already has three decks
of it, per spec 0140, hung on shells at three hundred, five hundred and
fifty and a thousand metres. Spec 0296 puts Valhalla at fifteen hundred,
which is above all three: the weather's own cloud is what you look down on
from up there, and a deck you are over cannot be the cloud you stand in.
So this belongs to the place rather than to the hour, the way the hall's
fire is its light and its painted ceiling is its sky.

**And it was written while Valhalla was at a hundred**, under the lowest
deck rather than over the highest. The argument was the same either way
and the reason it was the same is worth saying: a weather deck is a shell
round the whole world at one height, and a thing that belongs to one place
is not that whatever height the place is at.

**A raft, after two wrong shapes.** The first build was two rings of
cloud bodies round the lip, eleven to a ring at even angles. Jake, from
the foot of the bridge: *this reads like a zodiac, not heaven.* He was
right, and the reason is that from down there you see the whole thing face
on and small, where a ring is a wheel of countable signs with the place in
the middle of it. A ring is a shape and a shape has an outline.

So it is a disc instead: twenty-six hundred lumps, each taking its own
angle from its own seed rather than from its place in a list, so there is
no step between neighbours to find and nothing to count. It fills its own
middle, which is what stops it being a ring, and it reaches twelve times
the steading's own half-width, which is what puts it in the same register
as the weather's cloud rather than reading as an object hung over the
bridge.

The second wrong shape was between those two. Scaled to the ground's own
rectangle all the way out, the disc drew a gold crate in the sky: a wheel
traded for a box. The boundary now follows the ground's edge at the lip,
where the cloud should hug what it stands under, and rounds off over the
next half of the reach, so the far half of it knows nothing about the
shape of the place.

Each lump is a billboard turned to face the eye, wearing one of eight soft
outlines, and it grows a third wider for each share of the reach it stands
out: fine where you walk past it, broad where the only eye on it is at the
foot of the bridge.

**A floor, a bank and no roof.** The cloud hangs fourteen metres under the
yard and lies flat under the whole footprint, rises to a bank nine metres
proud just past the lip, and falls away again over the next two thirds of
the reach. The thick of the bank sits below the yard, so from the landing
you look out over it rather than at it, and only its topmost lumps break
the line. A lid over the top would make a room of the sky, which is the
opposite of the feeling asked for.

**Lit by nothing.** Colour is an unclamped multiplier in this engine and
anything over one glows with no light on it, which is the cellar's neon at
3.2 and the rainbow's bands at 2.0. A cloud the sun lights goes grey when
the sun goes down, and the thing at the top of the bridge is not supposed
to have an hour.

Handed through `sky::gives_off`, because a shell mesh is shaded by the
fill alone and a colour given raw comes out times the ambient, which at
noon is a fifth of it. The first build of this was a sandstorm.

**It turns.** Once round in two minutes, about two metres a second at the
rim, with each lump riding its own place in a swell so the bank rolls
rather than pulsing. Spec 0129's note about the pond: what makes a still
thing read as alive is that it is not quite still.

**It gives way to the way in, by fading.** The cloud turns and the bridge
does not, so sooner or later some of it is exactly where you walk. A gap
cut in the cloud would turn away with the cloud, so what holds is a rule
about the corridor instead: a lump within nine metres of the deck is
thinner for it, and one on the deck is not drawn at all. Measured from
the lump's own edge, because a lump is up to fifty metres across out at
the reach.

**And the first one moved the lump instead**, clamping it to the deck's
own height where it stood over the corridor. Jake, looking up the deck
from the foot, where that corridor is the whole middle of the view: *the
foreground clouds snap in and out of existence. They should not do that,
fade, like clouds do.* The deck stands at eighty-six degrees, so three
quarters of the way down it is only a few hundred metres up, and a lump
drifting in over it did not duck by three metres. It fell seven hundred,
in one frame, and was gone. Measured against a still camera a frame a
second apart, that was six points of a sixteen point change; what is left
is a steady ten, which is the bank turning.

**The nearest point on the deck is walked for, not solved.** The deck is
a cosine ease, flat at the foot and level again over the last seventh,
and the fade that replaced the clamp asked it for its height at the
lump's own x. At eighty-six degrees two metres of x is forty metres of
deck, so that point is nowhere near the nearest one, and lumps four
fifths of the way up came out clear while you stood inside them. A
hundred and twenty-eight points of the deck, built once a frame and
shared by every lump, puts them seven metres apart at the steepest of it.

## It was never in front of the tree, 2026-12-15

Jake, looking up from the field: *the clouds look like they're in front of
everything, even the tree.* They were. A lump eleven hundred metres away
painted itself over a crown fifteen metres from his eye, and the leaf's
own green came through it, so the cloud read as a thing hanging in the
near air rather than a thing round a hall on the horizon. Measured rather
than guessed: with the bank drawn, the texel at (200, 305) of his frame
was gold at (200, 186, 111); with it left out, the same texel was leaf at
(37, 53, 34).

**The bank is drawn where it is told to be.** `add_shell_mesh` marks a
mesh as sky and puts it at `OVER_ALL`, which spec 0099 draws after every
other see-through thing, and the engine's own note says why: a cloud deck
is over nearly everything in a world, and without that rung xanadu's tree
crowns painted themselves on top of a cloud between them and the eye. The
rung is right for a deck wrapped round the ball and nothing about this
bank asked for a different one.

**What was wrong is that the tree had stopped being solid.** The crowns
are pushed at one of `garden::SHADES` brightnesses, and the brightness was
multiplied into the whole `Vec4`: `aim::LEAF_CROWN` is written with an
alpha of one and `garden::shade_of` runs 0.835 to 1.045, so three of a
tree's four buckets left the solid run, wrote no depth in spec 0047's
cut-out prepass, and went into the translucent run among the clouds. There
they are not sorted against anything, and a shell at `OVER_ALL` is drawn
last by construction. `aim::shaded` multiplies the colour and leaves the
alpha, which is all this ever meant.

**It repaints every tree in the world**, which is the real cost and the
reason it is written down here rather than slipped in. A crown a few
metres from the eye is crisper and flatter now, because its sprigs hide
each other instead of blending; at the distance anybody stands from a tree
the two are within a shade of each other, which is what `scratchpad`'s
side by side shows. Thirteen blessed pictures moved for it.

**The bank still reads low from the field**, which was the other half of
Jake's note and is not answered here. It may be the same fault: a thing
that paints over your foreground reads as near, and near reads as low.
That is a guess and he is the one who can say.

## It banks up rather than lying flat, 2026-12-15

It was not the same fault, and the guess above was wrong. With the crowns
solid again, Jake: *the clouds are now behind the tree but they look like
they're only halfway up the bridge.*

**The cloud was not low. The bridge was higher than its own far end.**
Measured as angles over the eye's own horizon, from the walk fifty metres
short of the foot: the arc crests twenty-five degrees up, six hundred and
twenty-five metres along, and Valhalla at eleven hundred reads fifteen.
The crest wins because it is four hundred and seventy-five metres nearer,
and the ball takes a further hundred and eighty-eight off the far end by
falling away under it. The gold, hung at the hall, read seven to
twenty-two, so its top sat under the crest and its middle lay beside the
deck about a quarter of the way up. *Halfway up the bridge* was close to
the literal measurement.

**And no arc fixes it.** Eight combinations of rise, run and where the
climb levels were measured, and every one put the far end six to twelve
degrees under the crest; levelling at the last piece instead of at 0.86
halves it and costs the flat stretch you arrive standing on. An arch that
arrives level arches over the place it arrives at, seen from the other end
of itself. That is what an arch is.

**So the gold is a bowl now.** Past `BANKS_TO` the floor climbs again
rather than lying flat, to `PILES` at `PILES_AT`, and the slab thickens on
the same hump by `PILES_THICK`, because a sheet bent upward is still a
sheet: the first build of this raised the floor alone and came out as gold
foil. From the field the thick of it now stands two degrees over the arc's
crest, so the bridge is seen climbing into the heavens.

**The reach moved for it, and that is the whole of the design.** The crest
has to be far from the one person standing on the landing and near to the
one down in the field, and those are the same number pulled opposite ways:
every metre of height is worth five times as much at two hundred metres as
it is at nine hundred and fifty. At a reach of twelve there was no height
that did both, measured, and `PILES` of a hundred and fifty closed the sky
over the landing to forty-nine degrees. Twenty buys both. Wider than
twenty and the bank reaches back over the arc's own crest, and the last
third of the walk is spent under gold with the field seen through it.

**The view back down the bridge got better, not worse**, which was the
thing this was most likely to cost and was checked before it landed. The
flat raft sat at the walker's own height and the whole eastern view was
through it; lifting the mass away leaves the middle clear, and the world
below is sharp where it was a gold wash. The side views are a bank of gold
hills with open sky over them.

**Not done:** the deck between the arc's crest and where it enters the
bank is still a bright sliver standing in open sky, because the gold
clears the crest by two degrees and not by ten. Ten is a lid.

## Re-tuned for the height, 2026-12-17

Valhalla went to twenty-six hundred metres (spec 0296) and every number in
here was fitted at six hundred. What broke is the rule this spec exists to
hold: the gold stands over the arc's crest seen from the field, or the
bridge is seen going over the heavens rather than into them. At the new
height the crest read forty-one and a half degrees and the gold thirty-one,
and no bank anybody would call a cloud covers ten degrees at that distance:
measured, the lump the test counts would have wanted eight hundred and
sixty metres of lift.

So the arc gave way first, in `bridge::CLIMBS`, which brought the crest
down to where the cloud could reach it. Then three numbers here moved, and
they moved together because each alone ran out:

- `PILES` 110 to 260. On its own this is worth a third of a degree for
  every ninety metres, which is why it is not the whole answer.
- `REACH` 20 to 24. Wider brings the near rim of the bank toward the eye in
  the field, which is worth more per metre than height is.
- `CLEARS` 9 to 16. The wider, taller bank put cloud back on the deck at
  the arrival, which the other rule here forbids: the way in is cleared
  further from the deck to pay for it.

 — `glory::tests::it_stands_over_the_top_of_the_arc`,
`glory::tests::nothing_you_can_see_stands_on_the_way_in`

## What the tests hold

- `glory::tests::nothing_of_it_stands_where_you_walk`: no lump above the
  ground's level stands inside the footprint, at four moments of the turn.
  Cloud where you walk is fog.
- `glory::tests::it_closes_all_the_way_round`: seventy-two bearings, each
  with a lump across it. A gap is a wedge of plain sky, which is a thing
  to measure before it is a thing to look at.
- `glory::tests::it_fills_its_own_middle`: the zodiac test. Every quarter
  of the footprint has cloud under it, so what you look up at from the
  ground is a mass rather than an outline. This is the one that would have
  caught the first build.
- `glory::tests::its_bank_is_a_shore_and_not_a_hedge`: the thick of the
  bank is below the yard and its top is within six metres of it, so you
  see the world past it. Asked of `glory::lift`, which is what the draw
  asks too.
- `glory::tests::nothing_you_can_see_stands_on_the_way_in`: standing at
  head height at forty-one points along the deck, the cloud you would be
  inside adds up to nothing. Asked of what is drawn rather than of where
  lumps are, because the fix is a fade: a lump over the corridor still
  stands there and is simply not there to look at.
- `glory::tests::it_gives_way_gradually`: a metre of movement never costs
  more than a metre's worth of the fade. The negative control for the
  clamp, which this catches and the test above does not.
- `glory::tests::its_colour_is_light_and_not_paint`: the one mechanical
  fact behind the whole look. No test can say a thing looks golden.
- `glory::tests::it_stands_over_the_top_of_the_arc`: from an eye in the
  field, the thick of the gold on the arc's own bearing reads higher than
  the highest the deck reads anywhere along its run. Walked rather than
  worked out, because the deck's top in the sky is not its top in metres.
  Measured against the thick of the bank and not its last wisp: by the
  geometry's own edge this went green with two thirds of a degree while
  the render showed the deck standing clear of the cloud.
- `glory::tests::you_still_stand_under_sky_at_the_landing`: and from the
  landing the gold stays under forty-five degrees, wisps counted. The
  other end of the same number, and the pair of them is what says the
  reach had to grow rather than the height.

## Hand verified

`scratchpad/soft-foot.png` from the foot of the bridge, which is Jake's
own zodiac viewpoint re-shot; `scratchpad/soft-arrive.png` nine seconds
into the ride, coming up through it; `scratchpad/soft-out.png` from
outside and above, where it reads as a sea with the steading on it.

For the bowl, 2026-12-15: `scratchpad/t-arc.png` looking up the arc from
Jake's own spot in the field, against `scratchpad/g-arc.png` for the flat
raft it replaces; `scratchpad/u-w.png` from the landing over the hall and
`scratchpad/u-n.png` across the bank, which is where the sky has to stay
open; and `scratchpad/u-e.png` back down the bridge against
`scratchpad/w0-e.png`, which is the same view with the flat raft and is
the more veiled of the two.

## Not in this

**Anything that shades it by the hour.** It is its own light on purpose.

**Jake's judgement of the colour.** The gold, the density and the size of
a lump are his to settle, and these are a first build.
