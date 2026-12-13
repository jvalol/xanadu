# 0287: Hay is stems

**Status:** implemented
**Date:** 2026-12-13

Jake, standing on the loft a metre from the two heaps by the hay door:
*if these are supposed to be hay bales, they need a lot more detail. the
polygonal look doesn't land.*

Three things made that look, and they are listed in the order they
mattered, which is not the order anyone would guess.

## The lantern was blowing the facets out

`aim::MATTE` is a shininess of 64, which is a broad highlight, and the
loft's lantern hangs about a metre over these heaps. Every facet turned
toward it came back as a flat pale panel with nothing left in it. That is
most of what read as polygonal, and `aim::NO_SHINE` is the whole fix. Hay
does not shine.

It is worth saying how this was found, because it was not reasoned out.
Four rounds went on the geometry and the picture first, and the panels
survived every one of them unchanged. What settled it was noticing that
the panels were the same in Jake's own screenshot from before any of this
work, so they were never the new thing.

## There was no picture on it at all

The heaps were a flat colour, so a facet was a solid tone and the only
information in it was its shading. `carpet::straw` is a tileable half
metre of stems: eleven hundred of them, each a short ridge laid at its own
angle.

The stems take the higher of the two and not the sum. Added, a thousand of
them pile into a dome and the picture is a hill with a few scratches on
it; taken as a maximum they lie over one another, which is what a heap of
stems does and what gives the field its edges. The tone is carried along
with the height rather than worked out from it, so a stem is one shade
down its whole length: worked out from the height, every stem is pale in
the middle and dark at both edges, which is a picture of tubes.

`carpet::straw_bumps` is the same field through `normals_of`, so the
lantern catches along a stem rather than on a facet.

**A stem in the map is flatter than a stem is round**, and that is the
part that took a round to get right. At the two millimetres a stem
actually is, over a width of two, every slope in the map is past sixty
degrees: half the stems turn away from the light altogether and the heap
comes back in black patches. What a bump map is for here is the light
running along a stem, not the stem's own round.

## The facets were flat shaded

Spec 0284 gave every facet its own normal and then threw it a few degrees
off true, and that was right for as long as the heaps had no picture on
them: a flat-coloured facet that does not catch the light on its own is
not there at all. With straw on it the stems do that work, and all the
facets add is a shading step at every edge.

So the normals are averaged at the corners now and the throw is gone. The
silhouette stays angular, as a heap's is.

The throw had to go for a second reason: a bump map is read in the frame
the vertex normal sets, so a normal that is not the face's own tilts every
stem on that face with it.

## Laying the straw on

Arc length round a ring, as a share of that ring, carried on the widest
ring's own length.

Two distortions live in a picture laid on this shape and only one of them
can be taken out. Within a ring the waist's valleys make a step of the
same angle cover two or three times the distance on one side as on
another, so laid out by angle the stems come out long and thin where the
surface folds in and short and fat where it stands out. Between rings the
heap narrows toward its crown, which no flat picture laid on a dome gets
away from: by angle that one showed as every stem pointing at the top, a
thatched cone rather than a heap. It is a globe's problem and this takes
the globe's answer, which is to let the stems crowd at the pole.

The wheel is 34 round and 16 up, from 19 and 9.

## The bales got the same treatment and not the same picture

A bale standing next to a heap with stems on it was a box of card, so the
bales are drawn through the bump map too. But the loose picture on a bale
came out as a dark tangle of whips, which is wallpaper on a flat face
rather than a surface.

**A bale's face is not a heap's.** Loose hay is long stems lying every
way and that is what a heap shows. What a bale shows is a cut face, a
dense mat of stem ends packed tight. `carpet::pressed` is the same field
with the stems at two fifths the length and three times as many of them,
which reads as a cut face at a glance and still as pressed hay on the
bale's top, and one picture gets no nearer to both than that.

It is paler as well. The gaps a long stem leaves are shade down inside
loose hay, and a bale has no such depth to be in shade.

The bales keep their own drab against the heaps' warmer tone, which is a
difference the two have always had: a pressed bale's shaded side is
darker than loose hay under a lamp.

One tile a face, as a cube gives. The straw's half metre over a bale's
longest face stretches the stems by two thirds that way, and at the width
a stem is that comes to a millimetre and a half.

## Tests

- `carpet::tests::a_pressed_bale_is_packed_tighter_than_loose_hay` — the
  claim pressed hay makes: shorter stems, and enough more of them to fill
  the same ground. Controlled by leaving the count at loose hay's, which
  opens the face up rather than packing it.

- `barn::tests::the_straw_advances_with_the_hay_and_not_with_the_angle` —
  round a ring, how far the picture moves per metre of hay. Controlled by
  laying the uv out by angle, which runs it three times as fast in one
  place as in another.
