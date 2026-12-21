# 0329 A block carries the room's own thing

**Status:** implemented
**Date:** 2026-12-20

## Goal

Make a waiting block say which room it is waiting for without you having
to know the spectrum.

## What Jake asked for

2026-12-20, standing at the stack on the landing: *i still feel like
those blocks could have more obvious clues other than color. what color
corresponds to what?*

The question is the report. The clue was there and he could not read it.

## Why it did not read

A block carries the full `rainbow` across its top, the way a piece of
laid deck does, and the room's own colour only in the two kerb strips
down its edges. Those are `KERB_THICK * UNLAID_SCALE` across, 0.11 each,
on a block 2.6 wide: 8% of the top apiece, either side of a spectrum
that is identical on every block in the yard. Five blocks were five of
the same thing with a hairline of difference.

The colours themselves are right and stay. For the record they are
`room_colour`'s five stops, red first and violet last:

| room | colour |
| --- | --- |
| the fractal, dived into the set | red |
| the tesseract, stepped into the tesseract | amber |
| the mirror corridor, walked the mirrors | green |
| the glass ball, crossed the glass | blue |
| the sun, reached the sun | violet |

## Behavior

**Each block carries the thing its room is**, mounted on its south face:

- the set: the gallery's own picture, `self.mandel`, on a plate
- the tesseract: the shape off its plinth, `self.shown`, which turns
  here because it is the same mesh turning there
- the mirrors: a shard of cool glass, the one pinpoint highlight in the
  yard
- the glass: the ball, seen through as the one on the plinth is
- the sun: a disc of light, a colour over one, needing nothing shining
  on it

**Borrowed and not copied.** The picture and the tesseract are the room's
own texture and the room's own mesh. A second account of either is two
lists of one thing, which is the fault this building has written down
under a dozen names.

**On the south face.** The top of a block is where the rainbow is and is
also what the next course sits on, so most of a stack has no top you can
see. The east end is 0.34 from the next block's west end, so only the
last block in a course shows one. The south face is the long one, it
faces the lane you walk up, and every block in the pile has its own.

**And the stack moved back to the parapet**, from 0.25 off it to 0.02.
Nothing had ever said why it stood off, and the token wants every
centimetre between the stack and the lane: `TOKEN_WIDE` is 0.36 and the
lane is `WAY_WIDE` wide.

**`Waiting::whole` counts the token**, so the yard's own tests measure
the block with it on.

## What came back

2026-12-20, an hour later, standing at the stack with the first build of
the above: *the idea sounds good but this looks worse.*

Two things, and he was right about both.

**The token was a cannonball.** `TOKEN_WIDE` was 0.36 and the round ones
stood their whole width proud of a face half a metre tall, so each block
had a ball bolted to its side. It is 0.24 now, set on a panel of the
block's own stone `TOKEN_FRAME` across standing `TOKEN_PROUD` off the
face, and the round ones bulge out of that panel like a cabochon rather
than standing off it like a ball. A mason setting a mark in a face sinks
it in a panel.

**And the block's kerb was a panel too.** It was the deck's own kerb
taken down by `UNLAID_SCALE`, which is 0.22 by 0.22. Standing along the
stack, where the block's length is foreshortened to nothing, each one
read as a coloured square stuck flat to the block beside the token.
`UNLAID_LIP_THICK` and `UNLAID_LIP_UP` are half and a quarter of that,
which is paint on an edge: all it has to do now the token says which
room it is.

## Acceptance criteria

- nothing waiting stands in the landing's rail or the deck's kerb, with
  the token on it —
  `bridge::tests::nothing_waiting_to_be_laid_stands_in_a_rail`
- and none of it in the lane you walk up —
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`
- the token stands on the block and reaches past its south face —
  `bridge::tests::every_waiting_block_carries_a_token`
- and the block's own lip is a lip, wider than it is tall, off the same
  proportion as the deck's kerb —
  `bridge::tests::an_unlaid_block_is_a_piece_of_the_road`

Verified by hand: rendered at three spans from both places Jake stood.
The emblems read as set in the stone and the lip reads as an edge.

## Out of scope

**The mirror that reflects.** The corridor's panes are a render target
and a shard the size of a hand is not worth one. It is a cool plate with
a tight highlight.

**Lettering.** The nook's sign can stencil a name and a name would need
Jake's own words on it. The shapes do not.
