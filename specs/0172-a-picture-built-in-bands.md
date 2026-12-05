# 0172 A picture built in bands

**Status:** implemented
**Date:** 2026-12-04

## Goal

A picture worked out a texel at a time is built a band of rows at a time,
one band a core, so the arcade opens in nine seconds rather than thirteen.

## Why there is anything to fix

The sky's six shells and the world's map are 2048 by 1024 each, two million
texels, and every one of them is a sum of octaves worked out from its own
coordinates and nothing else. Nothing about that work is shared between two
texels, and on one thread it was most of the time the arcade took to open:
13.0 to 15.2 seconds to a drawn frame, with load itself 8.6 of it, measured
in `04469d2`.

The shape that fixes it was already in this repo twice. Spec 0081 built it
for the moon and `mandel` built it for the wall, each in its own file, and
the second copy shipped broken.

## Behavior

**`bands::by_row(tall, row)` is the whole of it.** `row` is handed one row's
number and gives back that row's texels, so a loop over a picture becomes
this call with its outer `for` taken off. Three places call it:
`land::faced`, and both of `sky`'s shell builders.

**A band of rows and not a row.** Every texel splits perfectly, so the only
cost here is handing the work out, and handing out a thousand rows costs
more than the rows do. One band per `available_parallelism`, four if the
platform will not say.

**The join is in order, so the picture is byte identical.** Every band is
collected and the bands are flattened in the order they were handed out,
not in the order they finish. That is what the test holds and the only
thing about this that can be wrong: a picture is not faster if it is a
different picture.

**The browser half is the point of the module.** `std::thread::scope` panics
the moment it spawns under wasm, and the arcade died there, before its first
frame, building the moon: the bands went into `moon` on 2026-11-15 and the
first browser build carrying them went up on 2026-11-23, so the site handed
out a black screen for four days. The gate builds the wasm and never loads
it, and `mandel` had already answered the same question for the wall, so
what `moon::at_once` copied was the shape of that code without the half that
made it run. Written here once, with both halves behind one name, so a third
copy cannot be made without it.

What it bought: 9.2 to 9.4 seconds to a drawn frame against 13.0 to 15.2,
and load itself 4.25 against 8.6.

## Acceptance criteria

- A picture built in bands is the picture built in one piece, with a band
  boundary falling inside it rather than off its
  end. — `bands::tests::a_picture_built_in_bands_is_the_one_built_in_one_piece`

### Verified by hand

- The arcade opens, and the browser build draws rather than showing black.

## Out of scope

**The two copies that already exist.** `moon::at_once` and `mandel` keep
theirs. They are a different shape: `at_once` takes a list of closures that
each write into their own slice, where this returns a row and joins the
rows, so neither is a call to this without being rewritten first. This is
the place a third copy would have gone, and that is all it claims.

**The gate still never loads the wasm.** The thing that let a black screen
stand for four days is unchanged by this. One module with both halves in it
makes the mistake harder to make again; it does not make it visible.

**What a row costs.** The bands are equal in rows and nothing weighs them,
so a picture whose rows differ wildly in work would finish with cores idle.
Every picture built this way reads the same field at every texel, which is
why that has not come up.
