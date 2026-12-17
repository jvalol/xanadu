# 0299 Glasir, the gold tree

**Status:** implemented
**Date:** 2026-12-17

## Goal

Jake, with a photograph of a painting of his own: *there should be one
special tree that looks like this*. Then, a message later: *ok,
spitballing, brainstorming, a tree like that feels like it should live in
valhalla, minas tirith style*.

The painting is a mass of yellow-gold strokes with red and orange through
it, flat-bottomed and wider than it is tall, standing on a short dark
trunk that opens into roots at the foot. Behind it, storm blue going to
teal. The gold reads because the sky behind it is dark.

Glasir is the tree of the myth this place is named for: it stands before
Valhalla's doors and its leaves are red gold. So the thing Jake painted
and the thing this yard was missing are one thing, and it has a name
already.

## Behavior

**One tree, and the arcade's own kind of tree.** `garden::Kind::Glasir`,
beside the pine, the bonsai, the fir, the oak and the aspen. A tree in
this world is a trunk turned on a wheel, a limb out to each mass of
foliage and a clump of sprigs on the end of each limb; writing a second
kind of tree for one tree is how two lists of one thing start, which is
the fault this building keeps making. What Glasir adds is its numbers.

**Where it stands.** The yard already has a fire south of the lane, so
the tree takes the north: the two stand either side of the way in with
the hall's door between them. Thirteen and a half metres out from the
yard's middle and ten and a half aside, which is four metres from the
eastern lip.

**At the rim, because the gold needs a dark sky behind it.** This place
stands in a gold cloud (spec 0297), so a tree in the middle of the yard
is gold on gold. Out at the lip, and since this morning (spec 0296) with
nine hundred metres of black space over the cloud, it has the painting's
own contrast available from inside the yard looking up.

**Fifteen metres to the leaf and fourteen across.** The hall's ridge is
six and a half, so this is twice the tallest thing up here. A tree that
is one of the things in a yard is a tree; the ask was for one that is
*the* thing.

**It burns.** Every other crown in this world is lit by what is around
it, which up here at night is a fire and a cloud, and the gold came out
olive. Glasir's sprigs are drawn through `sky::gives_off`, so the colour
written is the colour you see at any hour, and a point light under the
crown puts that gold back on the hall's gable and on the ground. A thing
that glows and lights nothing is a picture of a thing that glows.

**Its own four colours.** `aim::GLASIR_CROWN`, rather than one of the
eight a wood is painted from: two golds, a dark one for the crown's
underside and a red. Spec 0138 cuts a crown into one mesh a shade bucket
and the sprigs of a bucket are spread through the whole crown, so the red
bucket arrives as flecks through the gold, which is what the painting
does with a knife.

**Eighteen small masses and not six big ones.** Six was the first build
and it read as a bunch of petals: a sprig is sized off the mass it hangs
in, so the way to a crown with brushwork in it is more masses, each
smaller. Eighteen over four rings, none in line with another.

**The flare is the tree.** What makes the painting a tree and not a flame
is the trunk opening into roots: two metres three at the foot against a
flare of two metres six, so the bole is four and a half metres through
where it meets the ground and a third of that at the crown.

**The crown starts at two thirds of the height**, which is higher than it
was and higher than a tree of this shape wants, because the hall is in
the way: fourteen metres of crown over a yard thirty-three deep reaches
the hall's roof whatever is done about where the trunk goes, so the
lowest leaves have to pass over the ridge rather than through it.

**And the bole stops you.** `garden::trunk_box`, pushed into
`solid_anchored` with the fire and the woodpile. That box took its height
from nought rather than from the tree's own foot, which was the same
answer for every tree in the garden and the field and twenty-six hundred
metres wrong for this one.

**And a word to get to it.** `--go glasir`, standing twenty-two metres
south of the tree and looking up at it: that is most of the yard, a tree
fourteen metres across needing about half as far again as it is wide
before it reads as one thing. The hall's own landmark stands you inside
the hall, so before this the only way to look at the tree was to arrive
and walk out.

**Brighter than first written**, twice over and by three times in all:
Jake, 2026-12-17, *make the crown brighter*. The first palette was
read off the painting as a colour, which came out olive beside the gold
cloud: these are multipliers on a lit surface and the leaves shade each
other, so what is written has to be what the brightest of them should
reach rather than what the paint looks like.

## What the tests hold

- `valhalla::tests::glasir_stands_in_the_yard_and_clear_of_what_is_already_in_it`:
  the bole is inside the yard and in none of the four buildings, the
  fire, the woodpile or the lane. Asked of the box and not of the point,
  the bole being wider than some of the gaps up here.
- `valhalla::tests::the_crown_of_glasir_passes_over_what_it_reaches_across`:
  wherever a mass of it is over a building in plan, its underside is over
  that building's ridge.

## Hand verified

Four renders on 2026-12-17: arriving at the landing, from the hall's
door, from under the tree looking up, and from the yard's far corner.
The one that settled the shape was standing under it, which is the
painting's own view.

## Not in this

No second tree, no leaves on the ground, no seasons, and no fruit. The
myth has more to say about this tree and none of it is wanted yet.
