# 0273 — A roof is not a cope

**Status:** implemented

**Date:** 2026-12-11

## Goal

The roofs read as roofs after dark.

## Why there is anything to fix

Spec 0271 gave the roofs `aim::GARDEN_COPE`, on the reasoning that a
building has one lead and the garden's wall and the lantern's cap already
wore that one. The reasoning was wrong, and the picture says so: at
midnight from out in the field the roof came back (15, 18, 32), a flat
silhouette with no ridge and no slope in it.

A cope is a band a metre wide seen against the wall right under it, so a
dark number reads there. A roof is the largest surface this building has
and it is seen against the sky, so the same number is a hole. One
constant was never going to do for both.

## Behavior

`roof::LEAD` is the roofs' own colour, 0.26 against the copes' 0.15. The
ridge, the slope and the eaves line all read at midnight, and `moon.png`
is the test picture that shows it: the tall wing's gable now stands
against the moon instead of blotting it.

It lives in `roof` rather than in `aim`, which is where a colour belongs,
because `aim.rs` is under the copy signature and a colour added to it
unsigns the file. There is a line in the doc comment saying to move it
when the palette is next touched for its own sake.

Jake was shown this and a weathered copper at 0.185, 0.305, 0.275, each
at midnight and at noon, and took the lead.

## Acceptance criteria

- The gable stands against the moon — `tests::the_moon_is_drawn`
- And against it with cloud across it — `tests::the_cloud_crosses_the_moon`
- The roofs over the field read at dusk — `tests::the_field_is_drawn`

### Verified by hand

From `-30 10 -16 11.55 90 -20`, at midnight and at noon, against the same
camera with 0.15: the old one is a flat dark mass at either hour and this
one has the slope and the eaves in it.

## Out of scope

**Anything else wearing `GARDEN_COPE`.** The garden's wall and the
lantern's cap keep it. They are copes and this spec is about the
difference.

**A texture on the lead.** It is one flat colour over the largest surface
in the building, and standing close to it that will show. Nobody has
asked yet.
