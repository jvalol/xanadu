# 0199 The field reads alive

**Status:** implemented
**Date:** 2026-12-08

## Goal

A stand of trees out in the field looks like living woodland with a season
running through it, rather than one tree stood a thousand times in mustard.

## Behavior

Three things, each of which was holding the look back on its own.

**The crowns are mostly green.** `aim::LEAF_CROWN` is eight colours where
`LEAF_TURNED` was four. Six are greens, each a different green, and two are
turned ones kept bright. Before this, three broadleaves in four were painted
a season and the fourth was a 0.46, 0.60, 0.21 olive dull enough to read as
turned as well, so a frame of the pond came out mustard from end to end.
Jake, 2026-12-08: *the drab and depressing colors are there. trees should
look alive, most of them.*

Fallen leaves are their own list now. `aim::LEAF_FALLEN` is the three turned
colours the crowns used to share. Litter was `LEAF_TURNED` without its last
entry, which was right while a crown and the litter under it were the same
colours; once most crowns are green the two have stopped agreeing, and two
uses of one list that have stopped agreeing are two lists.

**A few trees are dead.** `field::bare` is true for one tree in
`field::BARE`, which is twelve. A bare tree draws its trunk and its limbs and
hangs nothing on them. Past `field::DETAILED` it is its far stem with no
foliage mesh; past `field::LUMPED` it draws nothing at all, which is right
rather than a gap, because a lump stands for a crown and at five hundred
metres the trunk under it is thinner than a pixel.

`bare` has its own hash mix rather than a slice of `field::which`. Both are
one number a tree taken off where it stands, which makes them look like one
question; they are two, and off one hash, retuning how often a tree dies
would repaint the field while repainting the field would move which trees
died.

**The sizes spread wider.** A field tree is `0.6 + roll * 1.1` where it was
`0.75 + roll * 0.55`. Three kinds over the old band gave nine heights
clustered close enough that a stand read as one tree again and again.

## Acceptance criteria

- About one field tree in twelve is bare, counted over the real scatter. — `field::turning_tests::about_one_tree_in_twelve_is_bare`
- Which trees died does not track what colour they would have been. — `field::turning_tests::which_trees_died_does_not_track_what_colour_they_were`
- Sixty-four places give nearly all of the palette, so the field is not one colour. — `field::turning_tests::two_trees_in_two_places_are_not_the_same_tree`
- A tree does not change colour because you walked past it. — `field::turning_tests::a_tree_in_one_place_is_always_the_same_tree`
- No crown reaches into the building, at the wider sizes. — `field::tests::no_crown_reaches_into_the_building`

### Verified by hand

- The field reads green and alive, with turned trees among it rather than
  instead of it. — `./target/release/xanadu --screenshot=bridge --picture-to /tmp/bridge.png` and look.
- A bare tree is a trunk and limbs and nothing else. — set `field::BARE` to 2,
  build, take the same picture, and put it back. A shot at one in twelve shows
  one bare tree and proves nothing about how it is drawn.

## Out of scope

- **The pond's own trees.** `pond::trees` decides its own sizes and is
  untouched here, so the grand trees round the water are the sizes they were.
  They take the crown palette and `bare` with every other tree.
- **The garden's trees.** Each is written down on its own with its own seed,
  which is what `aim::leaf_of` picks off in there, and the garden is pines.
- **Whether a bare conifer reads right.** `bare` is asked of every field tree
  and knows nothing of the kind, so a fir can be one, and it is drawn the way
  a bare broadleaf is: that kind's trunk and boughs with the crown left off.
  Nobody has looked at one.
- **Where the top of the size range stops being a tree and starts being
  scenery.** 1.7 is what the pictures were taken at and looked right in; it is
  a thing to look at rather than a thing worked out.
