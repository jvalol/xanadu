# 0392 A cloak to the thigh

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, in the hall: *a cape flows, with motion and wind, and goes past
the elbows. even my real life peacoat goes halfway past my thighs. the
cape could be impressive, right now it reads weak and flimsy.*

This reverses spec 0076's mantle, which cut the cloak back to the chest
because a closed lathe hanging to mid calf swallowed the arms and the
legs and came out a barrel with a head on it. What has changed since is
spec 0387's opening: the garment is not a closed shell any more, so what
keeps the figure under it readable is the way in rather than the hem,
and the hem is free to go where he wants it.

## Behavior

**It falls 0.74 instead of 0.35**, so the hem is at 0.73 against an
elbow at 1.098 and a knee at 0.504: halfway down the thigh, which is
where his peacoat ends.

**And it stands open 0.75 of a radian each side at the hem** rather
than 0.42. A cloak to the thigh closed to 24 degrees is the barrel
spec 0076 refused, and at 43 the tunic, the belt and both legs show
between the two falls of cloth. This is the number doing the work the
old hem did.

### The shoulder is written in metres now

`CLOAK_SHAPE` was rows of `v` up the cloak, so every one of them meant
a different height the moment the length changed: at 0.74 the old rows
would have spread the shoulder's own fall over a quarter of a metre.
What goes over a shoulder is the same five centimetres however long the
cloth below it is, so `CLOAK_SHOULDER` is that fall in metres and the
rows are a share of it. Below it the cloth runs from `CLOAK_WIDE` to
`CLOAK_HEM`, which is the fall, and is within a few degrees of plumb.

### And a person needs more room

`ROOM` is the widest thing anybody wears plus a hand's breadth, which it
has said in its own doc since the mantle went in. A cloak to the thigh
has to clear the arm further down than a mantle ever reached, so it is
0.838 across at the crest of a fold on the stoutest build and `ROOM` is
0.93.

## Acceptance criteria

- The cloth goes out over the shoulder at a shoulder's slope and then
  falls within ten degrees of plumb. —
  `people::tests::the_cloak_goes_out_at_a_shoulders_slope`
- The front stands open on the body at the belt, which is what the hem
  used to do. — `people::tests::the_cloak_stands_open_on_the_body_it_covers`
- It still clears the arm at every height, and two of them still pass
  without wearing each other. —
  `people::tests::the_cloak_covers_the_shoulders`,
  `people::tests::nobody_wears_anybody_else`
- And the hem is still not a level ring. —
  `people::tests::the_hem_is_not_a_level_ring`
- The figure anybody walks up to still matches its picture. —
  `tests::the_einherjar_is_drawn_close`

### Verified by hand

- The length was picked off a ladder at 0.35, 0.50, 0.62 and 0.74
  through the picture test's own camera, which is the one place a
  carving is seen close.

## Out of scope

**The motion and the wind, which is the other half of what he asked
for, and it is not done.** It was built and taken out again. A lean of
the whole garment a few degrees about the throat is nearly free, needs
no mesh, and carries a world wind rather than a wearer's, so three
einherjar facing three ways lean the same way. What it cannot do is
stay off the arms: the displacement grows with the drop from the
throat, 45 millimetres at the elbow and 50 at the forearm, while the
cloth only flares by 25 over the whole fall. Widening the cape chases
the binding point further down instead of clearing it, because the lean
outpaces the flare everywhere.

So the sway has to be in the cloth and not on the garment: nothing at
the shoulder, everything at the hem, which is a mesh rebuilt every
frame. One mesh means the wind is the wearer's and not the world's; one
mesh a wearer, of which there are four in this building, means it is
the world's. That is the decision, and it is Jake's.
