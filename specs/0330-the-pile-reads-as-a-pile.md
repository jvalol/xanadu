# 0330 The pile reads as a pile

**Status:** implemented
**Date:** 2026-12-20

## Goal

Make the stack of waiting blocks read as a stack, and make the five
emblems on it read as five different things.

## What Jake asked for

2026-12-20, standing at the stack with spec 0329 in: *the blocks are
stacked poorly, the clues need a little more clarity, they read as
random.*

Three faults in one sentence, and they are three.

## Why it did not read

**The course was the stone and not the block.** A block is its stone,
the strip of road floating a finger's width over it, and the lip down
either side of that. The stack stepped by `SLUNG.y`, which is the
stone's own height, so all three of those went inside the stone above
and only the top block in a column showed its rainbow. Five pieces of
rainbow road, stacked, showing two rainbows.

**A hand's width of setback is not a stack.** `UNLAID_APART` moved each
course 0.34 east on a block 1.4 long. A mason squares dressed stone up.
A quarter of a block of lean reads as a pile that has slipped, which is
what he saw.

**The panel was the colour of the stone it was in.** Spec 0329 set each
emblem on a panel of `aim::PIER`, which is the block's own colour, so
there was no panel: each emblem floated on a flat dark face with no
ground under it. A mark on a stone reads as a mark because what it sits
in is sunk.

**And three of the five emblems were the same two shapes.** A pale
square for the mirrors, a pale ball for the glass, a gold ball for the
sun. Knowing the rooms does not help you tell a pale ball from a gold
one at four metres, and a blank square is not a corridor.

## Behavior

The stack steps by `UNLAID_COURSE`, which is the whole block: its stone,
the road's gap and thickness, and the lip. Every course shows its own
band of rainbow and its own two lips, so a column of three is three
pieces of road rather than one.

The courses are squared up. `UNLAID_APART` is the gap between the two
blocks in a course and nothing else now.

The panel is `aim::THRESHOLD_RAIL`, a cool dark grey in a warm brown
stone, so it reads as sunk.

And the emblems are the rooms' own shapes rather than their colours:

| room | what stands on the block |
| --- | --- |
| the fractal, dived into the set | the gallery's own picture |
| the tesseract, stepped into the tesseract | the shape off its plinth |
| the mirror corridor, walked the mirrors | three panes standing in a row |
| the glass ball, crossed the glass | the ball on the plinth it stands on |
| the sun, reached the sun | a disc of sun in a skirt of its own colour |

The mirrors are a corridor and not a mirror, so three panes say it where
one square did not. The glass keeps its plinth, which is what tells it
from the sun at a glance: one sits on something and the other hangs.

## Acceptance criteria

- a course stands on the whole of the block below it, lip included, so
  every block in a column shows its own road —
  `bridge::tests::every_block_in_a_column_shows_its_road`
- the columns are square, with no course leaning out past the one under
  it — `bridge::tests::the_stack_is_squared_up`
- and the stack still stands clear of the rails and the landing's edge —
  `bridge::tests::nothing_waiting_to_be_laid_stands_in_a_rail`,
  `bridge::tests::nothing_waiting_to_be_laid_hangs_off_the_landing`

Verified by hand: rendered at three spans from where Jake stood. The
panels read as sunk, the three panes read as a corridor, and the sun is
not the glass ball.
