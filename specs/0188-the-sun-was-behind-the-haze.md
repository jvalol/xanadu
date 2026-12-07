# 0188 The sun was behind the haze

**Status:** implemented
**Date:** 2026-12-07

## Goal

There is a sun in the sky. Jake, after spec 0187: *now do the sun's own
disc*. Spec 0186 left it out of scope on the grounds that it drew white
where the sky round it was gold, and that turned out to be a note about a
thing nobody had seen: the disc was not drawn at all.

## Behaviour

`sky::sun_mesh` goes in through `Renderer::add_shell_mesh` rather than
`add_mesh`. That is the whole change.

**What `add_mesh` costs is the haze.** A plain mesh is drawn by `fs_main`,
which ends on `through_the_air_about_you`: spec 0140's air between the eye
and everything it is looking at, `1 - exp(-d * a_metre)` of the colour a
metre of it lends. The sun hangs at `sky_reaches(eye) * SUN_HANGS`, which
on the default world is 12,147 metres from a camera in the garden, and at
that distance the sum is one. What stood in the sun's place was the air's
own colour and nothing else.

**Measured and not reasoned.** The disc was painted a flat green and swept:
whole at 200 metres, whole at 2,200, half at 2,500, gone by 2,600, which is
where `1 - exp(-d * a_metre)` closes. Size made no difference at 20 times
the scale, and so made none to the diagnosis. The far plane stands at
24,245 and was pushed to 200,000 with no change; the air shell, the cloud
deck and the sky dome were each held out of the frame in turn with no
change; the near plane was raised, against the reversed depth of spec 0117,
with no change. With `Scene::air_about_you` not called at all the disc is
whole at its own 12,147. One line in, one line out.

**A shell and not a sky mesh.** `add_sky_mesh` would take it out of the
haze too, and takes the depth with it. `sky::sun_mesh` is a ball rather
than a billboard so that the hills cut it off the way they cut off the
moon, and a shell is the one of the two that keeps that: spec 0099's note
on `add_shell_mesh` is that a deck on a round world is a surface at a
place, which is what a sun is as well.

**And nothing else moved.** The colour is spec 0186's, unchanged. Three
round references moved, each by half a percent of their pixels, and each
is the same frame with a sun in it: `sun`, where the disc went from a
blue-grey smudge to white; `zenith`; and `bridge`.

### What the disc's own colour is, now that there is one

`sky::sunlit_disc` is `aim::SUN_DISC`, 11, 9.4, 7.4 against a screen's one,
closing to white as the sun goes down and reddened by `burnt`. At a
crossing that is 1.26, 0.82, 0.30, which draws 250, 208, 132 against a gold
sky of 248, 148, 9: a pale disc with an edge, half behind the ridge.

**A deeper path was built and is out.** `burnt` runs on `sunset`, which
tops out at one, so the reddest the direct beam can go is an apricot, and
the disc is the one thing in the frame that is the beam itself rather than
something the beam lit. Opening that for the disc alone was tried at four
and a half times the depth and drew 255, 149, 11 where the sky beside it is
248, 148, 9, which is the sky: the horizon band is a reddened beam too, so
the two converge by construction and the disc disappears into it. Half
again the depth drew 230, 175, 88, an amber disc darker than the sky in red
and duller against it than the pale one. The pale disc is the one that
reads, and it is honest besides: a sun is past one in every channel, and
past one in every channel is white.

## Acceptance criteria

- `tests::the_sun_is_a_disc_and_not_a_patch_of_haze`: the middle of a frame
  pointed along `sky::sun_at` is over 60 levels above the sky at the
  frame's edge in red and in green and no lower in blue. Put back on
  `add_mesh` the round world draws 115, 159, 220 against 84, 133, 219 and
  this fails. It is asked of the pixels because a reference cannot ask it:
  `tests::the_sun_is_drawn` is a picture of the sun that passed for as long
  as there was no sun in it.
- `tests::the_cloud_crosses_the_sun`: the disc with cloud about it, at the
  hour in a fair day where the ring 34 pixels out reads 161, 171, 197
  rather than 88, 132, 213. A thin veil over a channel already at one
  leaves the disc, and pushing the sun after the whole deck block rather
  than before it draws the same frame, so the order of the two is not what
  decides it.
- `tests::the_sun_is_drawn`, `tests::the_zenith_is_drawn` and
  `tests::the_bridge_is_drawn` on the round world, reblessed here.

## Out of scope

**The moon, which is drawn the same way and is not the same question.**
`add_mesh` puts it in the haze too, and on the round world `moon::stands_at`
is an orbit rather than a hang off the eye, so it is as far out as the sun.
The moon takes the sun's own terminator across its face through
`push_bumped`, which is the half of `fs_main` a shell does not have, so
this is a trade where the sun's was not.

**A glow round the disc.** A sun on the horizon has an aureole, and what is
there instead is spec 0187's gold band, which is the sky's own and is not
centred on the disc.

**`sun_showing` is still a share of the whole disc per hour**, so a lid
fades the sun out evenly rather than covering it.
