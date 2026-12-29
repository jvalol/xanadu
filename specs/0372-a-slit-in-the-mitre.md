# 0372 A slit in the mitre

**Status:** implemented
**Date:** 2026-12-28

## Goal

The bishop gets the diagonal cut across its mitre, which is the one mark that
says bishop rather than tall pawn.

Jake, after the knight's ears: *do the mitre.*

## Behavior

**A dent and not a cut.** Nothing in this building subtracts one solid from
another, and the answer every time has been the same shape the other way
about: a merlon stands on the rim rather than being taken out of it. A slit is
that again. The lathe's radius is pulled in along a line, and the line is
where a tilted plane meets the turned surface, which is the mark a saw leaves.

I told Jake this would want a sweep over part of a turn with capped ends. It
did not. It is six lines in the bishop's own point function and no new
primitive, because the shape of a saw's mark is a line on a surface and a
surface is what a lathe already has.

**It stops before it comes round.** A plane through a solid of revolution
meets it in a closed curve, so left alone this would be a collar and not a
slit. The dent is at full depth on the slit's own side, half its depth where
the piece is widest, and nothing at all a third of a square in front of the
axis. Half depth at the widest is deliberate: that is where the eye reads the
outline, and the nick in the outline is what carries the piece at a glance.

**Its floor is smoothed rather than a V.** A sharp apex lands between two
height samples at one angle and on one at the next, which drew the cut ragged.
The building's own smoothstep flattens it, which is a kerf's shape anyway.

**The bishop leaves the shared lathe**, because the slit needs 48 sides and 80
steps where the rest of the set is 16 and 26: at sixteen the mark is one flat.
That is about 7,700 triangles against 830, on four pieces, in a scene already
drawing 3.9 million.

**It faces the player it belongs to.** Everything else on this board faces the
opponent, the knight included, since that is how a set is laid out. A slit
nobody can see is a slit nobody asked for, and what you see from a chair is
the near rank's backs.

**The flat drawing does not carry it.** A panel square is
`(420 - 6) / 8 = 51.75` points and `glyph_scale` is `51.75 * 0.80 / 0.105`, so
the panel draws 394 points to the metre and a 3 mm bite is 1.18 points against
an outline drawn 1.25 wide. It would sit inside its own line. So `silhouette`
still reads `bishop_profile` and the mesh reads `bishop_point`, which is one
profile and two readings of it rather than two profiles.

## Acceptance criteria

- The mitre is cut at least 2.5 mm deep, across the mitre rather than at the
  bead or the collar. — `chess::tests::a_bishop_is_cut_across_its_mitre`
- The cut does not come round the front. —
  `chess::tests::the_cut_does_not_come_round_the_front`
- It is still a millimetre deep where the piece is widest, so the outline is
  nicked. — `chess::tests::the_cut_shows_in_the_bishops_outline`
- It bites rather than severing: wherever it cuts, more than half the radius
  is left. — `chess::tests::the_cut_never_eats_through_the_mitre`
- No part of the bishop hangs over its square. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`

### Verified by hand

- The slit reads as a cut and nicks the outline. — run `./stand --go chess`
  and look at a bishop on your own back rank.

## Out of scope

**The slit in the flat drawing**, for the arithmetic above: it is thinner than
the line the drawing is outlined with.

**A slit that goes through.** On a real set the saw sometimes passes right
across the thin upper mitre and leaves two lobes. That is two solids with a
gap and caps on four open ends, and at the size this is seen it would buy a
hole nobody can see into.
