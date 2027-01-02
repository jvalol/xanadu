# 0426 You can see what you are walking towards

**Status:** implemented
**Date:** 2027-01-01

## Goal

Draw the part of the bridge nobody has paid for yet, so that standing at
the head of the work you can see where the road goes and how far is left
of it.

## What Jake saw

Standing at the gantry with four spans up, looking the way the bridge
goes: *this clip doesn't work, the user has no idea what they're walking
towards.*

Replayed from his own log and rendered at his position: the gantry's head
beam, a floor of cloud lit yellow, and blue sky. Nothing else. Swept from
twenty degrees to seventy there is nothing in any frame. The same camera
with six spans standing has the rainbow running up out of the top of the
picture, which is the whole difference.

Valhalla is up there. It has stood from the first minute since spec 0305,
for exactly this reason — Jake, 2026-12-18: *having something up in the
sky unreachable until the trail is completed is a lure* — but from the
head of a four-span bridge it is eight hundred metres up and a thousand
away behind the weather, and nothing points at it.

## Behavior

`to_come_mesh` and `to_come_soffit_mesh` are the deck's own sweep over
the share of the run that is not built yet, from the reach to one. They
are drawn with the deck's own rainbow and the deck's own light, thinned.

**They join the head exactly**, because spec 0425 put the laid deck on
the finished curve an hour before this was written. Under the arc that
scaled with the reach the two would have crossed: the laid deck was a
whole arc to a point on the finished one, so a ghost of the finished one
would have run below it for most of its length and met it only at the
ends. There would have been nothing honest to draw.

**It is the alpha and not the colour.** Dimming is no lever here, because
`GLOW * CRESTS` is far past one: a quarter of it, a twelfth and a
thirtieth all clip to a full rainbow, and the first value that changed
anything was nought, which draws a black slab across the sky. Thinned to
`TO_COME`, three tenths, it is the thing itself seen through, with the
weather behind it. At a tenth it is a smear nobody would name; at one it
is a road you would walk onto.

**One sweep and not two.** `ribbon` took a `to` and now takes a `from` as
well, so the part that is built and the part that is promised are the
same code walking the same stations. A second account of the curve is the
drift this building keeps finding.

**Nothing once the bridge is whole**, which is the one case with nothing
left to promise, and the mesh is empty there rather than hidden.

## What it does not fix

**From the village it adds nothing.** Measured: a frame from the field
with one span standing differs by 0.02 per cent with this in. At two
kilometres the whole bridge is a shaft a few pixels wide and the part
that is promised is more of the same shaft. What this is for is the view
from the work, which is where Jake was standing.

## Acceptance criteria

- The rest of the arc starts at the head of the work and reaches the
  finished head. —
  `bridge::tests::the_rest_of_the_arc_runs_from_the_head_to_valhalla`
- And none of it is drawn over deck that is already there, which is the
  control on drawing the whole curve and calling it a promise. — the
  same test
- A finished bridge is promised nothing. —
  `bridge::tests::nothing_is_coming_once_the_bridge_is_whole`
- The deck and its soffit are unchanged by `ribbon` growing an argument.
  — `bridge::tests::the_treads_lie_under_the_drawn_deck`

### Verified by hand

- Rendered at Jake's own position from his log, four spans, looking up
  the line at twenty, forty-six and fifty-eight degrees. The rainbow
  runs up over the gantry and away.
- Rendered from the finished head's approach at four spans: the road
  arrives at Valhalla's door, where before the hall and the tree stood
  on a dome with nothing leading to them.

## Out of scope

**Three tenths is Jake's eye and not a test's**, the way `PUFF_DENSE` is.
What a test holds is that it is drawn and where.

**Anything that says what is at the top.** This says where the road goes.
Whether the hall at the end of it reads as somewhere worth going from a
kilometre below is a different question and nobody has asked it yet.
