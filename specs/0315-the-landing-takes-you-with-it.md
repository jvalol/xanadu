# 0315 The landing takes you with it

**Status:** implemented
**Date:** 2026-12-19

## Goal

Stay on the landing while the span you just laid winds out under you.

## What Jake saw

2026-12-19, the first time anybody had ever worked the crane: *i tried to
interact and instead fell through.*

He did. The landing rides the head of the work. Laying a span moves the
head one span along the arc, which is two hundred metres over the six
seconds `WINDS` gives it, so the floor left at thirty-three metres a second
while he stayed where he was. Measured with the carry taken out: **263.5
metres between the body and the landing it was standing on.**

## Why it had never happened

Before spec 0314 a span wound in the moment a room gave up its answer,
wherever you happened to be standing, and the one place you could not be
was the head of the work. Making the crane real put the player on the only
piece of this building that moves.

`winding` has existed since spec 0119 and its whole reason was that a span
which popped would be a notification rather than a thing happening. Nobody
has ever been standing in the right place to watch one.

## Behavior

A body on the landing is carried by the head's own step: its offset from
the old head, read in the old head's frame, laid down again at the new one.

**Carried and not re-placed.** The landing is ten metres across and where
on it you are standing is yours. A body set to the middle of it each frame
would be a body shoved about by its own bridge.

The deck is carried by `ride` and is not this. This is the landing, its
parapets, the gantry's posts and the blocks on it: everything that is
standing on the one slab.

## Acceptance criteria

- A span wound out under a body standing on the landing leaves it within a
  metre of where it stood, the whole six seconds. —
  `tests::a_span_winding_out_takes_you_with_it`

### Verified by hand

- Lay a span and watch it go out from the landing without touching
  anything.

## Out of scope

**A body in the air over the landing**, jumping as the span lays. It is
carried if it is within a step of the slab and a climb of its top, which is
where a jump is for most of its arc, and past that you land where you land.
