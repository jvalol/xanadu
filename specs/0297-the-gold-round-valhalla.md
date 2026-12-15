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

**A shore and a sea.** Two rings of cloud bodies round the middle of the
steading's ground: a near one just past the lip, and a wider, lower one
beyond it, offset half a step so the far ring stands in the near one's
gaps. One ring alone is a hedge round a yard. Eleven bodies to a ring,
thirty-four lumps to a body, each lump a billboard turned to face the eye
and wearing one of eight soft outlines.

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

**It ducks under the way in.** The ring turns and the bridge does not, so
sooner or later a body of cloud is exactly where you walk. A gap cut in
the ring would turn away with the ring, so what holds is a rule about the
corridor instead: any lump inside the deck's own width is pushed to three
metres under the deck's surface there, whichever body is passing.

## What the tests hold

- `glory::tests::nothing_of_it_stands_where_you_walk`: no lump above the
  ground's level stands inside the footprint, at four moments of the turn.
  Cloud where you walk is fog.
- `glory::tests::the_ring_closes_all_the_way_round`: seventy-two bearings,
  each with a lump across it. A gap is a wedge of plain sky, which is a
  thing to measure before it is a thing to look at.
- `glory::tests::it_lies_under_the_way_in_and_not_across_it`: every lump
  over the deck's run and inside its width is under the deck's own height
  there, which falls away eastward.
- `glory::tests::its_colour_is_light_and_not_paint`: the one mechanical
  fact behind the whole look. No test can say a thing looks golden.

## Hand verified

`scratchpad/glory-foot5.png` from the foot of the bridge, `glory-in3.png`
from the landing looking west over the steading, `glory-side2.png` from
beside it.

## Not in this

**Anything that shades it by the hour.** It is its own light on purpose.

**Cloud over the top.** A lid would make a room of the sky, which is the
opposite of what was asked for.

**Jake's judgement of the colour.** The gold, the density and the size of
a lump are his to settle, and these are a first build.
