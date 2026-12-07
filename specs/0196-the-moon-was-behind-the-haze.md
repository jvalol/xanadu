# 0196 The moon was behind the haze

**Status:** implemented
**Date:** 2026-12-07

## Goal

There is a moon over the garden and it has been a smudge the colour of the
sky since the world became a ball. Jake, having watched the film clip:
*do the moon fix*.

## Behaviour

`moon::mesh` goes in through `Renderer::add_airless_mesh` rather than
`add_mesh`. That is the whole of the change here; the engine's half is its
spec 0141.

**What `add_mesh` cost was the haze.** A plain mesh is drawn by `fs_main`,
which ends on `through_the_air_about_you`: the engine's spec 0140, the air
between the eye and everything it is looking at, `1 - exp(-d * a_metre)` of
the colour a metre of it lends. On the round world `moon::stands_at` is a
place on a ring rather than a direction hung off the eye, and from the
garden that place is 5,880 metres away, where the air over the ray is 6.2
deep and covers 0.998 of it. Against a night sky of 15, 30, 61 the disc
drew 22, 36, 61: seven levels of red, the same blue, and no face on it at
all.

**Measured before anything was built.** An eclipse was ruled out first,
`light.reaches` being 1.000 across the whole of the clip, the phase 30.7
degrees and `showing` 1.000, so the moon was fully lit and fully up the
whole time. The haze was then read off directly at the pose: `a_metre`
0.001057 at the eye over 5,880 metres.

**And not spec 0188's shell, which is the sun's answer.** That was tried
and shot: `add_shell_mesh` takes the disc out of the haze too, and the same
midnight frame comes to 35, 42, 66, with the seas showing and the face flat
from limb to limb. `fs_sky` lights a surface with `abs(dot)` of a share the
instance carries, and the push that draws it carries none, so a shell moon is its
albedo times the ambient fill and nothing else. Spec 0138 took the baked
terminator off the face and gave the lighting to the engine, with Jake's
call on the record and its cost named; a shell hands that straight back.
With the air off instead the frame reads 96, 95, 104.

**Nothing else about the moon moves.** It is still depth tested, so the
ridge cuts it; still bumped, so the craters have relief; still pushed
before the cloud decks, and a deck still crosses in front of it.

## Acceptance criteria

- `tests::the_moon_is_drawn`, reblessed here. The disc goes from a blue
  smudge a few levels off the sky to a grey face with its seas, its craters
  and its terminator on it, in 2.1 per cent of the frame's pixels and
  nowhere outside the disc's own box.
- `tests::the_cloud_crosses_the_moon`, reblessed here, 2.4 per cent and the
  same box. The deck still passes in front, which is what this one is for:
  an airless mesh is not a shell and does not move in the order.
- The engine's own claim is its
  `renderer::asked::an_airless_mesh_is_not_drawn_through_the_air`.

## Out of scope

**The sun stays on its shell**, per spec 0188. A disc past one in every
channel wants no lambert, and the shell buys it the deck ordering besides.

**`moon::showing` is still a fade on the colour**, so a moon going down
dims evenly rather than being cut by the land. The land cuts it in the
frame because the ridge is in front of it; the fade is about the horizon.

**The stars are not drawn at all**, so nothing was asked about whether they
are behind the haze as well.
