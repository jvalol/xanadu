//! The sign on the roof, which is what the building looks like from out
//! there. Spec 0293.
//!
//! Spec 0036 sold the climb on one thing: height, and the only sight of the
//! arcade from outside itself. Spec 0057 went and measured what you actually
//! see from the landing and answered it with the imaginarium, an eighteen
//! metre tower that stood on the roof and was most of the skyline. Then spec
//! 0063 parked the imaginarium, and nothing took its place. What is left to
//! look at is seven metres of flat roof a hundred and thirty eight metres
//! off, nine degrees below the eye, which presents a dark line and a lantern.
//!
//! So this is the thing that stands up. Spec 0057 left the question open in
//! as many words, as a mast or a vane and possibly a light on it, and said
//! the decision was Jake's because it is what the building looks like.
//!
//! **A sign and not a mast**, because a mast says nothing. The one thing a
//! shape on this roof can do beyond breaking the line is say what the place
//! is, and the building already owns the word and the neon to write it in:
//! `neon::SAYS` is the hall's own sign over the near end of the aisle, and
//! this is the same name turned outward. Nothing new is said anywhere.
//!
//! Lit at the same colour and the same multiplier as the cabinets and the
//! hall's sign, since it is the same stuff. The can stays nearly black for
//! the reason `neon`'s does: a lit tube on a lit box is a box.

use glam::{vec3, Vec3};

/// The can: across the roof, up, and through.
///
/// **Sized by what reads at a hundred and thirty eight metres**, which is
/// where it was looked at from and is the only distance that decided any of
/// this. A degree is 2.4 metres out there. Fourteen across is just under six
/// degrees and three and a quarter up is a degree and a third, so what
/// arrived at the landing was a lit bar about ninety pixels by twenty in
/// that window. The lettering inside it is half a degree and is not readable
/// from there, which is right: you read it walking up to the building, and
/// from the bridge you see that the building has a sign.
///
/// **The eye that reads it has moved to the foot**, per spec 0296: the
/// landing is fifteen hundred metres up now and sees the roof in plan. From
/// the foot the sign is forty-four metres off and twice the size it was
/// written for, so nothing here needs changing and the numbers above are
/// kept as the reason they are what they are.
pub const WIDE: f32 = 14.0;
pub const TALL: f32 = 3.25;
pub const THICK: f32 = 0.42;

/// How far the can's foot stands off the roof it is bolted to.
///
/// **Tall enough to be a frame rather than a parapet.** The whole of what
/// this spec is for is vertical extent, and a sign laid against the roofline
/// adds its own height and nothing else. On these legs the top of the can is
/// nine metres over the lid, which is three and three quarter degrees from
/// the landing against the roof's own two, so the sign is the taller half of
/// what you see. It is also what a rooftop sign actually looks like.
pub const LEGS: f32 = 5.5;

/// A leg, and how far out from the middle the pair of them stand.
///
/// Out near the ends rather than under the middle, which is where the load
/// of a thing this wide goes and what stops it reading as a lollipop.
pub const LEG: f32 = 0.34;
pub const LEG_AT: f32 = 0.74;

/// The tube run: how thick a tube is, how far it stands out of each face,
/// and how far inside the can's outline it sits.
///
/// All three are `neon`'s, scaled by how much bigger this can is. They are
/// not derived from it in code: a tube is a tube and a reveal is a reveal,
/// and the two signs would want to part company the moment either is
/// changed for how it looks rather than for how big it is.
pub const TUBE: f32 = 0.22;
pub const PROUD: f32 = 0.16;
pub const INSET: f32 = 0.10;

/// How much of the can the lettering keeps clear at each end.
pub const MARGIN: f32 = 0.80;

/// What it burns at and how far its light reaches.
///
/// **The reach is set by the lid and not by the sign.** A point light in
/// this engine casts no shadow, so a lamp over a roof lights the room under
/// it straight through the slab. That is spec 0057's own finding and the
/// reason the lantern beside this one has no lamp at all: *a lamp up there
/// lights nothing it is for and does light the hall through the lid.*
///
/// This one has a lamp because a sign on five and a half metres of leg is
/// not a box sitting on the slab: there is a gap for the light to land in,
/// and what a lit sign has to put on the ground from out there is the roof
/// it stands on. A bar alone is a bright patch in the dark and the lid under
/// it is what says the bar is on a building.
///
/// So the reach is cut to just past the legs. The first number here was 14,
/// reasoned from the sign being outdoors with nothing near it, and
/// `the_glass_room_is_drawn` had spec 0064's room washed pink through two
/// floors: four per cent of a picture whose whole rule is that its bays are
/// the only light in it.
pub const LIT: f32 = 0.86;
pub const RANGE: f32 = 7.2;

/// The lid it stands on: the highest one the building has.
///
/// **Read off the lids rather than written down**, the way
/// `room::Room::lantern` reads the lid under the doorway. The hall's roof is
/// the tallest thing left and the sign belongs on the tallest thing, and a
/// pair of coordinates copied out of a test would be two lists of one roof.
pub fn roof(room: &crate::room::Room) -> blitzkit::collision::Aabb {
    room.lids()
        .into_iter()
        .reduce(|tallest, lid| {
            if lid.max.y > tallest.max.y {
                lid
            } else {
                tallest
            }
        })
        .expect("the building has a roof")
}

/// The middle of the can.
///
/// Over the middle of that lid, facing west, which is where the bridge is.
pub fn at(room: &crate::room::Room) -> Vec3 {
    let roof = roof(room);

    vec3(
        roof.center().x,
        roof.max.y + LEGS + TALL * 0.5,
        roof.center().z,
    )
}

/// The tube run, as four bars: a middle relative to the can and a size.
///
/// `neon::tubes` laid the other way about. That sign spans x and faces z,
/// because it hangs across an aisle you walk down; this one spans z and
/// faces x, because it is read from a bridge due west of it.
pub fn tubes() -> [(Vec3, Vec3); 4] {
    let through = THICK + PROUD * 2.0;
    let across = (WIDE - TUBE) * 0.5 - INSET;
    let up = (TALL - TUBE) * 0.5 - INSET;

    [
        (Vec3::Y * up, vec3(through, TUBE, across * 2.0)),
        (Vec3::NEG_Y * up, vec3(through, TUBE, across * 2.0)),
        (Vec3::NEG_Z * across, vec3(through, up * 2.0, TUBE)),
        (Vec3::Z * across, vec3(through, up * 2.0, TUBE)),
    ]
}

/// How wide the lettering is drawn, which is the can inside its tubes.
pub fn span() -> f32 {
    WIDE - (TUBE + MARGIN + INSET) * 2.0
}

/// How tall the lettering is drawn.
///
/// **Off the hall's sign rather than chosen, and this one is derived where
/// the tube and the reveal are not.** Those are a tube and a reveal and the
/// two signs are free to want different ones. This is neither: the quad
/// carries one picture of one word in one font, and how tall it stands for a
/// given width is a property of that picture. Written down a second time it
/// came out 1.70 against the 1.52 the word is, and the first render had
/// ARCADE stretched sideways with the E running into the tube.
pub fn letters() -> f32 {
    span() * crate::neon::LETTERS / crate::neon::span()
}

/// Where a leg stands and how long it is: its own middle and its size.
pub fn legs(room: &crate::room::Room) -> [(Vec3, Vec3); 2] {
    let at = at(room);
    let foot = roof(room).max.y;
    let long = at.y - TALL * 0.5 - foot;
    let middle = foot + long * 0.5;

    [-1.0f32, 1.0].map(|side| {
        (
            vec3(at.x, middle, at.z + side * WIDE * 0.5 * LEG_AT),
            vec3(LEG, long, LEG),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> crate::room::Room {
        crate::room::Room::of(crate::games())
    }

    /// Spec 0293: it stands on the roof rather than in the air or through it.
    ///
    /// **Both ends of the leg, because either alone passes while floating.**
    /// A leg whose foot is on the lid can still be short of the can, and one
    /// that reaches the can can still start in mid-air. This walks the whole
    /// of it: lid top, leg foot, leg head, can bottom.
    #[test]
    fn the_sign_stands_on_the_roof() {
        let room = room();
        let roof = roof(&room);
        let at = at(&room);

        for (middle, size) in legs(&room) {
            let foot = middle.y - size.y * 0.5;
            let head = middle.y + size.y * 0.5;

            assert!(
                (foot - roof.max.y).abs() < 0.01,
                "a leg's foot is at {:.2} and the roof at {:.2}",
                foot,
                roof.max.y
            );
            assert!(
                (head - (at.y - TALL * 0.5)).abs() < 0.01,
                "a leg's head is at {:.2} and the can's foot at {:.2}",
                head,
                at.y - TALL * 0.5
            );
            assert!(
                roof.min.x <= middle.x
                    && middle.x <= roof.max.x
                    && roof.min.z <= middle.z
                    && middle.z <= roof.max.z,
                "a leg stands at {:?}, which is off the lid",
                middle
            );
        }
    }

    /// Spec 0293: it stands on the tallest lid the building has.
    ///
    /// The point of the thing is vertical extent, so standing it on a low
    /// roof would spend the legs climbing back to where it should have
    /// started.
    #[test]
    fn it_stands_on_the_tallest_roof() {
        let room = room();
        let roof = roof(&room);

        for lid in room.lids() {
            assert!(
                lid.max.y <= roof.max.y,
                "a lid reaches {:.2} and the sign stands at {:.2}",
                lid.max.y,
                roof.max.y
            );
        }
    }

    /// Spec 0293: its light lands on the roof and stops in it.
    ///
    /// **Both ends, and the second is the one that bit.** A reach too short
    /// leaves the sign a bar hanging in the dark over nothing; a reach too
    /// long goes through the slab, because a point light here casts no
    /// shadow, and lights the rooms below. At 14 it washed spec 0064's glass
    /// room pink through two floors.
    ///
    /// The slab's own thickness is the whole of the margin between the two,
    /// which is why this is asked of the lid rather than of a number.
    #[test]
    fn its_light_lands_on_the_roof_and_stops_in_it() {
        let room = room();
        let roof = roof(&room);
        let reaches = at(&room).y - RANGE;

        println!(
            "the lamp reaches {:.3}, with the lid from {:.3} to {:.3}",
            reaches, roof.min.y, roof.max.y
        );

        assert!(
            reaches <= roof.max.y,
            "the lamp stops at {:.2}, which is {:.2} short of the roof it \
             is meant to land on",
            reaches,
            roof.max.y
        );
        assert!(
            reaches >= roof.min.y,
            "the lamp reaches {:.2}, which is under a lid whose foot is at \
             {:.2}, and a point light here goes through it",
            reaches,
            roof.min.y
        );
    }

    /// Spec 0293: it reads from the bridge, which is the only reason it is
    /// here.
    ///
    /// **Asked as the angle it covers and not as a height**, because the
    /// whole argument is about what arrives at an eye out in the field. The
    /// roof it stands on presents about two degrees of flat, and this holds
    /// the sign and its legs to more than that, which is what *the taller
    /// half of what you see* means. The control is standing it flat on the
    /// lid.
    ///
    /// **From the foot of the bridge and not from its landing**, which is
    /// spec 0296. The sign was sized against an eye at the landing, a
    /// hundred and thirty eight metres off and nine degrees above it. The
    /// landing is fifteen hundred metres up now and looks eighty-five
    /// degrees down at a roof it sees in plan: the sign covers three
    /// hundredths of a degree from up there and nothing would make it read.
    /// What still looks at the building from outside is the foot, forty-four
    /// metres off, where the roofline is seven degrees up and the sign
    /// eighteen. That is the view the climb now starts from, and the sign is
    /// the taller half of it by a wider margin than it ever was.
    #[test]
    fn it_is_the_taller_half_of_what_the_bridge_sees() {
        let room = room();
        let top = crate::bridge::foot(room.reaches);
        let eye = top.y + 1.6;
        let at = at(&room);
        let roof = roof(&room);

        let off = glam::vec2(at.x - top.x, at.z - top.z).length();
        let down = |y: f32| (eye - y).atan2(off).to_degrees();
        let covers = down(roof.max.y) - down(at.y + TALL * 0.5);

        println!(
            "the sign is {:.0} m off, from {:.1} to {:.1} degrees down, \
             covering {:.2}",
            off,
            down(roof.max.y),
            down(at.y + TALL * 0.5),
            covers
        );

        assert!(
            covers > 2.0,
            "the sign covers {:.2} degrees from the foot of the bridge, \
             which is no more than the roof it stands on",
            covers
        );
    }
}
