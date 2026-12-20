# 0324 The bridge is drawn over the cloud

**Status:** implemented
**Date:** 2026-12-20

## Goal

Stop the sky painting itself on the road you are standing on.

## What Jake asked for

2026-12-20, at the head of the climb with the rail a metre from his eye:
*clouds appear over it.* They were, and on the deck as well: wisps of
stratus lying across a rainbow two hundred metres above the highest cloud
in the world.

## Why it happened

Nothing about the bridge. A cloud deck is drawn at the engine's
`OVER_THE_WORLD`, which is spec 0099 and is right: a deck is over
everything a world has in it, and without that rule the field's tree
crowns paint themselves over a cloud between them and the eye, which
reads as snow lying on the field.

`sky::DECKS` hangs at thirty, fifty-five and a hundred on the ruler, which
`world::scaled` puts at three hundred, five hundred and fifty and a
thousand metres. Bifröst reaches 2,600, and you walk it. Over most of its
length the sky's own cloud is below you, and over the whole of the landing
it is.

## Behavior

The deck, its soffit and the two kerbs are drawn at the engine's
`OVER_ALL`, which spec 0146 puts above the shell a cloud deck hangs on.
`bridge::drawn_over_the_sky` is the one place that says so.

**The banks stay in the world.** They are the earth the arc comes out of,
they lie on the grass, and the cloud over them is cloud over the field.

**A rung and not a sort.** A mesh's place among the see-through things is
written once, and the deck runs from the grass to the top of the sky, so
no single answer is right along the whole of it. What this costs runs the
other way: standing in the field, a cloud between you and the far end of
the arc no longer covers it. That is a kilometre away, through a surface
that is see-through anyway, against a rail at arm's length. Bifröst
standing clear of the weather is also the right story for it.

## Acceptance criteria

- The climb goes past every one of the sky's cloud decks, which is the
  whole reason its road is drawn over them. —
  `bridge::tests::the_climb_goes_past_every_cloud_deck`

### Verified by hand

- No cloud lies on the rail or the road from the head. — `./stand --spans 3`
  and look along the deck and at the kerb beside you.
- The field still has cloud over it and not under it. — stand in the
  garden and look up, and look down from the head at the trees.

## Out of scope

**Ordering two see-through things by where they are.** That is blitzkit
spec 0152 and is unbuilt. It would not answer this on its own either: a
shell centred on the world has no one distance, and what decides here is
which of the two is higher rather than which is nearer.

**The lower spans.** A cloud at three hundred metres standing between you
and a span at a hundred is drawn behind it now. One mesh, one rung.
