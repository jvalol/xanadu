# 0336 The wind veers with height

**Status:** implemented
**Date:** 2026-12-22

## Goal

Three cloud decks that go three ways, not three speeds along one track.

## What Jake asked for

From a clip, 2026-12-22: *some layers of clouds appear to be moving with
each other when they should be separate layers of the atmosphere.*

## Why they moved together

`shell_turn` built one axis and handed it to every deck:

    let axis = Quat::from_rotation_z(TILTS.to_radians()) * Vec3::Y;
    Quat::from_axis_angle(axis, since * TURNS * rate)

`TILTS` leans that axis twenty degrees off the world's pole, and spec 0140
says why: the arcade stands on the pole, so a shell turning about it spins
the cloud round your zenith and carries it nowhere. That is right and it
stays.

What it left is that a rate is not a direction. The sheet at 0.6, the
cumulus at 1.0 and the cirrus at 1.9 all travelled the same way overhead,
three speeds along one line. From under it that is not three layers, it is
one layer smeared: the eye reads the common direction long before it reads
the three speeds.

Spec 0140 has a test for this and the test could not see it.
`the_decks_cross_rather_than_keeping_station` asks that each deck turn
faster than the one below, which three shells on one axis do perfectly
well. A speed test cannot fail a direction fault.

## What a sky actually does

It veers. Friction drags the wind near the ground out of the gradient it
sits in and the drag unwinds with height, so the low cloud and the high
cloud cross at an angle. That angle is most of how a sky says it has
layers in it, and it is the one thing about a layered sky a person can
read without being told: high cloud going one way over low cloud going
another.

## Behaviour

`Deck::veers` is a bearing for the deck's own axis round the world's, and
`shell_axis` builds the axis from that bearing and `TILTS` together. The
sheet is at nought, so the sky keeps the track it has always had and the
other two are turned off it rather than off an axis nobody can point at.
Cumulus is thirty degrees round, which is about what a morning's wind does
between the ground and the cloud base. Cirrus is seventy-five, because the
jet a cirrus deck rides is not the breeze the sheet is in.

The arcade stands on the pole, so the flow overhead is at a right angle to
the bearing: a bearing apart is a direction apart, degree for degree.

The standing half of every deck has a rate of nought and does not turn at
all, per spec 0142, so none of this touches what the sea brews.

## Criteria

- Each deck crosses the sky at least twenty degrees off every deck under
  it, and the higher it stands the further round it is:
  `garden::tests::each_deck_takes_its_own_way_across_the_sky`.
