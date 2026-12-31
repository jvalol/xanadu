# 0408 The costliest passes keep their places

**Status:** implemented
**Date:** 2026-12-31

## Goal

The last line of the cost readout can be read while the game is
running.

## Behavior

Jake, 2026-12-31: *the debug text. last line, the order of
measurements changes.*

That line is spec 0407 of the engine's columns: which pass of the
frame is the dear one. It is built by sorting every pass by what it
cost *this frame* and taking the top four, so two passes a hundredth
of a millisecond apart trade places several times a second and the
reader is chasing names across the line instead of reading numbers.
Four columns that each hold a different thing from one frame to the
next is four columns nobody can read.

Two things were moving and both are stopped.

**The numbers are smoothed.** `gpu_passes` is what the last frame's
timestamps said, and a GPU timestamp on this machine moves by a tenth
of a millisecond frame to frame on a pass that has not changed at
all. Every other number on this plate is a median over a window, for
exactly this reason; these were the raw reading. They are a running
mean now, carried across by name so a pass keeps its history when the
list is read again.

**The order is the frame's own.** The engine hands them back in the
order they run, which does not change while you stand still and
changes only by a room's worth when you walk. The sort picks which
four are worth the line; it no longer decides where on the line they
go. Dearest-first was the wrong half of the idea: a reader looking for
the dear one reads four numbers, and a reader watching one pass
wants it in the same place every frame.

A pass that is not in this room's four drops off the line, which is
the one jump left. It takes a change of room to do it, and a change of
room is the thing the whole plate is for.

## Acceptance criteria

- The last line names its passes in the order the frame runs them,
  whatever they cost. —
  `tests::the_dearest_passes_keep_the_frame_s_own_order`
- And it is the four dearest of them. —
  `tests::the_cost_lines_name_the_four_dearest_passes`
- A pass's number on the plate is a running mean, it gets where it is
  going inside half a second, and one this room has not shown before
  starts where it is. —
  `tests::a_pass_s_reading_settles_rather_than_jumping`
