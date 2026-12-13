# 0271 — The arcade has an outside

**Status:** the massing is built. The rest of what is named below, the
plants on the far side of the wall, the wall's own length, and anything
finer than a ridge, is not, and is written here so the next reader knows
it was seen rather than missed.

**Date:** 2026-12-11

## Goal

From the field, the arcade reads as a building.

## Why there is anything to fix

Jake, 2026-12-11, having flown the length of it: *the wall doesn't make
sense, it feels like an artifact of a previous idea.* Then, with a clip:
*the wall is problematic for a few reasons.*

`field::wall` stands at x -18.85, 0.55 thick and 4.20 high with two
courses of cope on top of it, and it follows you, so from anywhere in the
field it runs 160 m either way. What it fronts is 35 m of building: one
storey topping out at 3.21 with one wing at 7.00. The wall was a metre
taller than most of what it was the front of.

Four things came out of one line.

**It stands in the middle of the building's own base.** `base::around` is
x -50.45 to 8.40. The wall is at -18.85, so 27 m of the arcade's stone
apron lies east of it with no way to it, and the rock's skirt steps along
z -26.60 and z 83.30 run the full width and are sliced by it.

**Plants stop dead at it.** `field::bears` is `open` and two more
questions, so nothing is ever sown east of the line. From 200 m up the
island is treed on one side of the wall and bare on the other, a clean
edge down the middle of it.

**It crosses the beach and carries on into the sea.** Same picture. The
ground running out from under it changes nothing, because what it is
built off is a half plane and not the ground.

**And there was nothing behind it**, which is this spec.

The one line is `field::open`:

    pub fn open(reaches: f32, at: Vec3) -> bool {
        at.y > -0.1 && at.x < starts(reaches)
    }

Spec 0040 took that shape out of `field::underfoot` and wrote down why: a
region cannot help being a region, so stop asking where a body is and ask
what is under its feet. `open` never had the same treatment, and all four
of the above are that half plane showing through. Spec 0195 cleared out
the flat world's ring of hills for the same reason, that a ball's edge is
its own curve. The wall is the last of that family standing.

**The wall is not the thing to take out first.** `field::wall` returning
nothing was tried: 1426 tests pass and six fail, three of them picture
references and one of them a test that only asserts the wall reaches a
given z. The two that matter are the walks, and spec 0040 records what
they catch, that a body walking east out of the field ends 78 m inside
the building. The arcade has no outside on that side, nothing is drawn
there, and nothing stops you. Sow the far side without building the
outside and you get a planted field on both sides of a fence with nothing
behind it, which is worse than what we had.

So the outside comes first, and the massing comes first in that.

## Behavior

`roof::roofs(room)` gives one roof per storey of the building with sky
over it. Each is the lid it covers, grown by `EAVES` across the span, with
a ridge along the lid's longer axis and a rise of half that span times
`PITCH`.

**Taken off `Room::lids` and not written out.** A roof listed here as
boxes is a second account of where the building is, which is the fault
this building has fought under six other names.

Two questions get it from eleven lids to four roofs.

**Which lids have sky over them.** `topmost` drops any lid another lid
contains and stands above. Three of the hall's bays are under the tall
wing's floor and are not roofs.

**Which lids are one storey.** `joined` takes two lids at one height that
meet along a whole edge as one. The hall's top is bays 3.96, 2.08, 3.96
and 5.40 wide; a roof apiece is a corrugation, one roof over the four is a
building. Two that merely overlap are not joined, since a lid lapping its
neighbour is a storey drawn twice rather than a storey twice as long.

What the building wears, as ridge heights: 10.78 over the tall wing, 6.99
over the range beside it, 5.38 over the long east spine and 5.38 over the
east wing. The cope on the wall tops out at 4.46, so all four clear it.

**The eaves oversail across the span and not along the ridge.** The tall
wing runs to z -9.20 and the range next to it starts at -9.50, so a gable
overhang hangs over its neighbour's roof.

**In the lead the copes wear.** `aim::GARDEN_COPE` is already on the
garden's wall and on the lantern's cap. A building has one lead.

**The pitch is one mesh**, a prism a metre each way with its ridge along
z, closed at both gables and underneath, stood once per roof and turned a
quarter when a ridge runs the other way. Closed underneath because two
slabs leaning on each other is a roof you can see into from either end,
and from under the eaves a hole.

## Acceptance criteria

- the building wears four roofs, and has more lids than that, so the merging is doing something — `roof::tests::the_building_wears_four_roofs`
- every ridge stands clear of the cope on the wall the field sees — `roof::tests::every_ridge_stands_over_the_field_wall`
- no roof is under a storey of the building — `roof::tests::no_roof_is_under_a_storey`
- a lid wider than it is long gets its ridge the other way — `roof::tests::a_ridge_runs_the_long_way`
- two lids join only when they are at one height and meet along a whole edge — `roof::tests::only_a_whole_edge_joins_two_lids`
- the pitch mesh is closed: every edge of it is on two triangles — `roof::tests::the_pitch_is_closed`

### Verified by hand

- The arcade stands over its own wall from out in the field. —
  `target/release/xanadu --fly --pose "-70,2,-8,3.55,90,-1,292"`

## Out of scope

**The roofs are drawn and not collided.** Nothing in the building reaches
them on foot and a flight goes through them. `standing_on` is unchanged.

**Everything finer than a ridge.** No gables dressed, no chimneys, no
verge, no gutter, no courses. The lead is flat. This is a massing and it
is meant to be looked at and sent back.

**`field::open`.** Rewriting it to ask what `underfoot` asks is the next step
and it is not this one. It decides the sowing, the drawing and the wall's
own length, and all three want looking at together once there is a
building for the wall to belong to.

**The wall's length.** It still follows you 160 m either way and it still
crosses the beach. Shortening it is the same piece of work as the line
above.

**The building's other three sides.** This is the elevation the field
sees. Nothing has been done about what the arcade looks like from behind,
which is still a place you cannot get to.
