# 0295 A plank bridge on the way

**Status:** implemented
**Date:** 2026-12-14

## Goal

Jake: *village bridge*. Spec 0294 put water across the way to the village
and left the gravel walking into it. This is what crosses it.

## Behavior

**A timber footbridge on the path, skewed to the water.**

The path and the brook meet at about forty degrees. A bridge square to the
water would be the shorter one and the walk would cross it corner to
corner; a skew bridge is longer and is what you get wherever a lane meets a
stream at an angle. So this lies along the walk, and you go straight over.

Two stringers, about thirty planks laid across with a gap you can see the
water through, and a handrail of four posts and two rails a side. It wears
`aim::VILLAGE_TIMBER`, which is the village's own.

**Its beams rest on the lip and that is what sets its height.** The brook's
lip stands a quarter of a metre over the field and the bank rises to it as
a ramp you walk up, so a deck laid on beams bedded in that lip has its top
one plank higher: 0.30. The first build put it at 0.52, from an argument
that the beams had to clear the lip as well as the water, which is a thing
a beam bridge does not have to do and which made a step up onto a stage.

**And no piles.** A bent wants something to stand in. This water is five
centimetres deep in a channel a quarter of a metre down, so a pile from the
beams to the bed is ten centimetres long, which reads as a mistake rather
than as a pile. Two stringers over eight metres is a long way for a plank
bridge, and is what this one is.

**The gravel rides the berm and stops at the channel.** The brook's berm
stands a quarter of a metre over the field for 2.7 metres either side of
the lip, and a path laid flat under it is a path that vanishes for ten
metres and comes back, which is what the first render showed: the way to
the village disappeared well before the bridge and the bridge stood in
grass. `brook::rides` gives the berm's height outside the lip and holds at
the lip inside it, so the gravel walks up the bank; the faces over the
channel itself are cut out, because a step of gravel under the planks is a
ford nobody asked for.

**It is the one built thing out there that is neither a tree nor the
ground**, so it goes on `field::solid_turned`'s list, which is the turned
one. The deck is one slab under the planks' tops and the two rails are one
box each: thirty plank boxes would be thirty colliders doing one box's
work, and the gaps between them are gaps you would fall into.

## What the tests hold

- `plank::tests::it_lands_on_dry_ground` — each end of the deck, and a
  stride beyond it, is clear of the water.
- `plank::tests::it_stands_over_the_water_rather_than_in_it` — the beams
  are over the water and the deck is at the lip. Two questions that look
  like one: what you cross, and what you step onto it from.
- `plank::tests::two_can_pass_on_it` — 1.88 clear between the posts
  against two bodies at 1.80. The first build was 1.90 wide and 1.68
  between its rails, which is one body and most of another.
- `plank::tests::the_deck_covers_the_gap_cut_in_the_path` — the gravel is
  cut by a rule about water and the deck is sized by a rule about the
  bridge, and nothing but this makes the second cover the first. At 7.6
  metres the margin at each end was two centimetres, which is a number
  that agrees by luck; the deck is 8.4.
- `plank::tests::the_posts_stand_beside_the_planks_and_not_on_them` — the
  seventh outing of two coplanar faces, caught before it was drawn.

Each was run against a broken copy and watched to fail.

## Hand verified

Walking up to it on the path, `scratchpad/plank-approach.png`: the deck
under you, the brook under that, the gravel going on to the village the
other side. From the walk at ten metres, `plank-walk2.png`. From straight
over it, `plank-above2.png`, which is the one that shows the skew and shows
the gap in the gravel sitting inside the deck.

## Not in this

**A ford, a stepping stone, or anything else to cross by.** There is one
way over.

**Wear on it.** No moss, no worn planks, no rope. It is new.

**The rainbow bridge** is spec 0117's and is a different thing with the
same word on it. This one is `plank` for that reason.
