# 0342 The ledger is cut to be read

**Status:** implemented
**Date:** 2026-12-23

## Goal

The writing on the runestone's ledger is a size somebody chose, and the
lines are broken to fit it. Editing the copy no longer resizes the stone.

## Why

Jake, standing at the stone: *the stone slab could be bigger, it's a
little small to read.*

The slab was small and the writing on it was smaller. Spec 0119 cut every
row at one size and worked that size out from the longest line the stone
could ever say, which is the right instinct backwards: it makes a sentence
nobody is looking at the thing that decides how big every other sentence
is. The line about the sun was rewritten on 2026-12-18 from 85 characters
to 126, and the writing went from 2.25 centimetres to 1.33 with nothing
anywhere saying so. The block it laid used a quarter of the face and the
rest of the slab was bare.

## Behavior

**A row of letters stands [`bridge::LEDGER_TYPE`] on the stone**, from the
top of its capitals to the foot of its descenders, whatever the copy says.

**A line too wide for the face is broken, not shrunk.** `bridge::wrapped`
packs words in until one will not fit, which is the fewest rows, and then
splits the line about evenly into that many so a block of centred type
does not come out as a long row and a short one. A line that will not fit
in [`bridge::SLOT_ROWS`] rows fails the gate, which is a sentence to
shorten or a stone to widen, asked out loud rather than paid for in letter
size.

**Every entry has the room for two rows whether it takes two or one**, so
an entry already written stays where it is when the one above it fills in,
which is spec 0119's rule and the reason the block is laid out for all
five. A one-row entry sits halfway down its slot. Two rows of one entry
sit [`bridge::LEDGER_LEADS`] apart and two entries [`bridge::LEDGER_PITCH`],
both in cap heights, so a sentence broken in two still reads as one
sentence.

**The slab is 2.2 by 1.15 metres**, where it was 1.5 by 0.62. Width is
what decides how much a row can say and length is how many rows there is
room for, and the writing wanted both. Spec 0119 tried 2.1 across on the
bank it had and the slab stood out past the rubble on both sides, so the
bank goes with it: [`bridge::RUBBLE_OUT`] reaches 2.9 metres where it
reached 2.15, carrying 290 pieces where it carried 160, and the stone
stands that much further from the bridge, `RUNE_ASIDE` being the footing's
reach and not the stone's.

The picture is cut at 800 pixels a metre rather than 1024, a row of
letters being 29 pixels at this size, and costs 6.5 megabytes rewritten
five times in a run.

## Acceptance criteria

- No line the stone could ever say wants more rows than an entry has. —
  `bridge::tests::no_entry_wants_more_rows_than_its_slot`
- Every row handed back fits the face as it is, rather than being taken
  down by `cut_in`. — `bridge::tests::a_row_of_the_ledger_fits_the_face_as_it_is`
- The writing arrives at the size the stone says, read off the picture. —
  `bridge::tests::the_writing_on_the_ledger_is_the_size_it_says`
- Every row is cut at one size and lands where the layout puts it, read
  off the picture rather than off the arithmetic. —
  `bridge::tests::every_row_of_the_ledger_is_cut_at_one_size`
- An entry already written does not move as the rows fill in. —
  `bridge::tests::an_entry_already_written_does_not_move`
- Every row lies on stone you can read rather than in the heap. —
  `bridge::tests::every_line_of_the_ledger_lies_on_stone_you_can_read`
- The corners of the slab lie within the bank at its narrowest. —
  `bridge::tests::the_ledger_lies_within_the_bank`
- The picture is the slab's own shape, so no letter is stretched. —
  `bridge::tests::the_ledgers_picture_is_the_slabs_own_shape`

### Verified by hand

- The ledger reads from where the building stands you. — run
  `./stand --done --go stone` and read it without walking closer.

## Out of scope

The copy itself, which is Jake's. Shortening a line is still what buys the
most room on this stone, and nothing here asks for it.

Three rows an entry. Fifteen rows of writing do not fit the face at any
size worth reading: the stone runs out downwards before a sentence runs
out sideways, and the slab would have to grow again to hold them.
