# 0300 The deck stays in the frame

**Status:** implemented
**Date:** 2026-12-17

## Goal

Jake, off his own ride: *going up or down the bridge, the bridge i'm on
should be in view. it's disorienting if while going on it all i see is
sky.*

He is describing a real picture. Standing a thousand metres up the deck
with a level sight line, the ride going down, the deck falls away sixty
degrees under the middle of the frame and there is nothing else out
there: the picture is sky with a thread of rainbow in it, and a thread
gives you neither a heading nor a sense of how fast you are moving.

Going up it is the crest that does it. The deck's top is flat, and flat
at twenty-six hundred metres read on the ball tips twenty-one degrees
under the world's horizontal, so the line you have been climbing swings
through fifty-seven degrees in a quarter of a second. A view that stays
where it was arrives at Valhalla looking at the sky.

## Behavior

**A window round the deck's own line, not a camera of its own.** While
the bridge is carrying you, the view may sit anywhere within
`DECK_IN_VIEW` of the way the deck runs; inside that window the mouse
and the arrows are untouched, which is forty degrees of sky to look
around in. Outside it the view is brought back, and only the component
that is outside: a glance up at the cloud is still a glance up at the
cloud, two seconds later.

**Only while it is carrying you.** Standing on the deck to look about is
a thing to be allowed to do, and the window would make a telescope of
it. The test is that the frame moved you, which on the deck is the ride
and nothing else, nothing there being resolved against a collider.

**And nothing while you are looking across it.** Half a right angle
either side of the deck's own line is the half where the answer means
anything; a body turned to look out over the field has none of the deck
in the picture whatever its pitch, so there is nothing for a window to
hold.

**Eased, as a share of what is left**, which is `bridge::HOLDS_THE_LANE`'s
idiom: quick where the view is far outside the window, slow as it
arrives. A clamp is the same thing at infinity and reads as the game
taking the mouse off you.

**Read ahead of you in time, not in length.** The line is taken off a
chord of the deck `DECK_READS` seconds in front of you rather than the
tread under your feet. The crest is covered four times as fast as the
middle, so a fixed sixty metres of run is a third of a second down there
and a tenth at the top, which is where the lead is wanted. With the
chord the view is already coming down onto the landing while the deck
under you is still climbing.

**On the ball and not flat.** Spec 0136's idiom. Flat the deck climbs
seventy-eight degrees where the map lays it at sixty-two, and sixteen
degrees is half a frame.

## What the tests hold

`tests::riding_the_deck_keeps_it_in_the_frame` rides it both ways from a
level sight line, which is what walking onto the deck leaves you with,
and holds the deck's own line inside half the camera's own field of
view, every frame of both rides. The worst of it is the crest at
twenty-five degrees off the middle against a frame of thirty.

Its negative control is the window taken out: the line goes sixty-two
degrees off the middle, which is the picture Jake described.

## What is left

The window is held about the line of the deck and says nothing about
where the surface of it falls in the picture. Coming down it is a thread
at the bottom of the frame with the world beyond it, which reads as
descending; going up it is the whole lower half. If the way down ever
wants the deck under it properly, the answer is a narrower window on
that leg and not a second mechanism.
