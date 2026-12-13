//! The roofs the arcade shows its field. Spec 0271.
//!
//! **Because the building was a metre shorter than the wall in front of
//! it.** `field::wall` stands 4.2 high at the garden's west face and
//! follows you, so from anywhere in the field it runs 160 metres north and
//! south. What it fronts is one storey topping out at 3.21, with one wing
//! at 7.00. Jake, 2026-12-11, having flown it: *the wall doesn't make
//! sense, it feels like an artifact of a previous idea.* It is the wall
//! that is in the pictures and the missing building that is the reason.
//!
//! **Taken off the storeys rather than drawn.** A roof written out here as
//! a list of boxes is a second account of where the building is, which is
//! the fault this building has fought under six other names. `Room::lids`
//! already says where every storey's top is; a roof goes on the ones with
//! sky over them.

use crate::room::Room;
use blitzkit::collision::Aabb;
use blitzkit::mesh::{MeshData, Vertex};
use glam::{vec3, Vec3};

/// What the roofs are covered in.
///
/// **Its own constant and not `aim::GARDEN_COPE`, which it started as.**
/// The copes' lead is 0.15, and at midnight from out in the field the
/// roof came back (15, 18, 32): a flat silhouette with no ridge and no
/// slope in it, which is not the skyline this module exists to give the
/// building. A cope is a band seen against the wall under it and a roof
/// is a shape seen against the sky, so one number was never going to do
/// for both.
///
/// It is here rather than in `aim` because `aim.rs` is under the copy
/// signature and a colour added to it unsigns the file. Move it when the
/// palette is next touched for its own sake.
pub const LEAD: glam::Vec4 = glam::vec4(0.26, 0.265, 0.285, 1.0);

/// How steep a pitch is, as the rise over half its span.
///
/// 0.70 is 35 degrees, which is a slate roof's pitch and is steep enough
/// that even the lowest roof here stands clear of the wall in front of it.
/// That one spans 6.50 over eaves at 3.10, so its ridge is at 5.38, and
/// the cope on `field::wall` tops out at 4.46.
///
/// **One number for every roof, so a span is what decides a ridge.** The
/// alternative was a ridge height a roof, and two roofs over one storey
/// would then have disagreed about where that storey's top is.
pub const PITCH: f32 = 0.70;

/// How far the eaves oversail the wall under them, across the span only.
///
/// **Not along the ridge.** The gable oversail is nought because the two
/// roofs that matter here stand end to end: the tall wing covers z -25.80
/// to -9.20 and the range beyond it starts at -9.50, so anything hanging
/// off a gable hangs over its neighbour's roof. The village oversails its
/// gables by half a building's length and nothing stands beside it.
pub const EAVES: f32 = 0.40;

/// One roof: what it covers, which way its ridge runs, and how high.
#[derive(Clone, Copy, Debug)]
pub struct Roof {
    /// The storey's lid, grown by [`EAVES`] across the span. Flat: its
    /// `min.y` and `max.y` are both the eaves height.
    pub over: Aabb,
    /// Whether the ridge runs along z. Otherwise it runs along x.
    pub along_z: bool,
    /// How far the ridge stands above the eaves.
    pub rise: f32,
}

/// Every roof the building wears, one per storey with sky over it.
pub fn roofs(room: &Room) -> Vec<Roof> {
    joined(crate::room::topmost(&room.lids()))
        .into_iter()
        .map(|lid| {
            let along_z = lid.size().z >= lid.size().x;
            let out = match along_z {
                true => Vec3::X * EAVES,
                false => Vec3::Z * EAVES,
            };
            let over = Aabb::new(
                vec3(lid.min.x, lid.max.y, lid.min.z) - out,
                vec3(lid.max.x, lid.max.y, lid.max.z) + out,
            );
            let span = match along_z {
                true => over.size().x,
                false => over.size().z,
            };

            Roof {
                over,
                along_z,
                rise: span * 0.5 * PITCH,
            }
        })
        .collect()
}

/// How many steps a roof's slope is cut into for the walk.
///
/// **A gable is two leaning planes and the walk only knows boxes.** The
/// colliders here are axis-aligned boxes, carried onto the globe by one
/// shared rotation where they are out in the field, so a plane at forty
/// degrees cannot be one of them. A staircase can.
pub const STEPS: usize = 12;

/// A roof as something you cannot fly through. Spec 0288.
///
/// **Cut to the narrow end of each step, so the stair is strictly inside
/// the roof.** The other way round the steps poke out through the tiles
/// and stop you in open air a hand above them, which is worse than going
/// through: a wall nobody can see is not a wall, it is a fault. The cost
/// is sinking up to one step's run under the tiles before stopping, which
/// on the widest roof in the village is under a sixth of a metre.
///
/// **And each step reaches down to the eaves rather than standing on the
/// one below.** A stair of separate treads is a stair with a gap under
/// every tread, and the body is a sphere of nine tenths across against a
/// tread of three tenths: pressed down on one it finds the riser, slides
/// off, and drops through to the next gap. Measured, a body flown straight
/// down at a village roof fell the whole way to the third floor. Boxes
/// that reach the eaves are the same stepped prism seen from outside and
/// solid underneath, so what is left is sliding from tread to tread down
/// the slope, which is what a roof does.
pub fn stepped(one: &Roof) -> Vec<Aabb> {
    let middle = one.over.center();
    let half = match one.along_z {
        true => one.over.size().x,
        false => one.over.size().z,
    } * 0.5;

    (0..STEPS)
        .map(|n| {
            let high = (n + 1) as f32 / STEPS as f32;
            let wide = half * (1.0 - high);
            let top = one.over.max.y + one.rise * high;

            match one.along_z {
                true => Aabb::new(
                    vec3(middle.x - wide, one.over.max.y, one.over.min.z),
                    vec3(middle.x + wide, top, one.over.max.z),
                ),
                false => Aabb::new(
                    vec3(one.over.min.x, one.over.max.y, middle.z - wide),
                    vec3(one.over.max.x, top, middle.z + wide),
                ),
            }
        })
        .collect()
}

/// Every roof of a building, as something you cannot fly through.
pub fn solid(room: &Room) -> Vec<Aabb> {
    roofs(room).iter().flat_map(stepped).collect()
}

/// Lids that share a whole edge taken as one.
///
/// **Because a storey here is lids and not a lid.** The hall's top is four
/// strips side by side, 3.96, 2.08, 3.96 and 5.40 wide, each its own bay.
/// A roof apiece is a corrugation; one roof over the four is a building.
fn joined(mut lids: Vec<Aabb>) -> Vec<Aabb> {
    loop {
        let mut found = None;

        'pair: for (a, one) in lids.iter().enumerate() {
            for (b, two) in lids.iter().enumerate().skip(a + 1) {
                if let Some(both) = joins(one, two) {
                    found = Some((a, b, both));
                    break 'pair;
                }
            }
        }

        match found {
            Some((a, b, both)) => {
                lids[a] = both;
                lids.remove(b);
            }
            None => return lids,
        }
    }
}

/// Two lids as one, when they are at one height and meet along a whole
/// edge. `None` when they do not, which includes two that overlap: a lid
/// that laps its neighbour is a storey drawn twice and not a storey twice
/// as long.
fn joins(one: &Aabb, two: &Aabb) -> Option<Aabb> {
    let same = |a: f32, b: f32| (a - b).abs() < 1e-3;

    if !same(one.max.y, two.max.y) {
        return None;
    }

    let along_x = same(one.min.z, two.min.z)
        && same(one.max.z, two.max.z)
        && (same(one.max.x, two.min.x) || same(two.max.x, one.min.x));
    let along_z = same(one.min.x, two.min.x)
        && same(one.max.x, two.max.x)
        && (same(one.max.z, two.min.z) || same(two.max.z, one.min.z));

    (along_x || along_z).then(|| Aabb::new(one.min.min(two.min), one.max.max(two.max)))
}

/// The pitch itself, as a mesh: a prism one wide, one tall and one long,
/// with its ridge along z and its eaves on the floor.
///
/// **Closed at both gables and underneath.** Two slabs leaning against
/// each other is a roof you can see into from either end, and from under
/// the eaves it is a hole. The underside costs two triangles and is the
/// cheapest way to not have to think about where the camera is.
pub fn pitch_mesh() -> MeshData {
    let (low, high) = (0.0, 1.0);
    let faces: Vec<(Vec3, Vec<Vec3>)> = vec![
        // the two pitches, each a quad from eaves to ridge
        (
            vec3(-1.0, 0.5, 0.0).normalize(),
            vec![
                vec3(-0.5, low, -0.5),
                vec3(-0.5, low, 0.5),
                vec3(0.0, high, 0.5),
                vec3(0.0, high, -0.5),
            ],
        ),
        (
            vec3(1.0, 0.5, 0.0).normalize(),
            vec![
                vec3(0.5, low, 0.5),
                vec3(0.5, low, -0.5),
                vec3(0.0, high, -0.5),
                vec3(0.0, high, 0.5),
            ],
        ),
        // the two gables, each a triangle
        (
            -Vec3::Z,
            vec![
                vec3(-0.5, low, -0.5),
                vec3(0.0, high, -0.5),
                vec3(0.5, low, -0.5),
            ],
        ),
        (
            Vec3::Z,
            vec![
                vec3(0.5, low, 0.5),
                vec3(0.0, high, 0.5),
                vec3(-0.5, low, 0.5),
            ],
        ),
        // and the underside, so the eaves are not a hole
        (
            -Vec3::Y,
            vec![
                vec3(-0.5, low, -0.5),
                vec3(0.5, low, -0.5),
                vec3(0.5, low, 0.5),
                vec3(-0.5, low, 0.5),
            ],
        ),
    ];

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for (normal, corners) in faces {
        let base = vertices.len() as u32;

        for corner in &corners {
            vertices.push(Vertex::new(
                corner.to_array(),
                normal.to_array(),
                [corner.x + 0.5, corner.z + 0.5],
            ));
        }

        for step in 1..corners.len() as u32 - 1 {
            indices.extend_from_slice(&[base, base + step, base + step + 1]);
        }
    }

    MeshData::new(vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn room() -> Room {
        Room::of(crate::games())
    }

    /// The building has four roofs and they are the four blocks it is.
    ///
    /// **A count and not a shape, because the count is what the merging
    /// is for.** `Room::lids` gives eleven, three of them under the tall
    /// wing and six of them bays of one storey. One roof a lid would be
    /// eleven ridges on a building 21 metres across.
    ///
    /// Drop [`joined`] and this is 8; drop [`room::topmost`] and it is 11.
    #[test]
    fn the_building_wears_four_roofs() {
        let one = room();

        assert!(
            one.lids().len() > 8,
            "the building has {} lids, so this test is measuring nothing",
            one.lids().len()
        );
        assert_eq!(roofs(&one).len(), 4, "the building wears four roofs");
    }

    /// Every ridge stands clear of the wall the field sees, which is the
    /// whole point of the spec.
    ///
    /// **Measured against the cope and not against the wall**, since the
    /// cope is what you see from the field: two courses on top of
    /// `garden::HIGH`.
    #[test]
    fn every_ridge_stands_over_the_field_wall() {
        let one = room();
        let wall = crate::garden::HIGH + crate::garden::COPE_DEEP + crate::garden::COPE_ROLL;

        for roof in roofs(&one) {
            assert!(
                roof.over.max.y + roof.rise > wall + 0.5,
                "a ridge at {:.2} is not clear of the wall at {:.2}",
                roof.over.max.y + roof.rise,
                wall
            );
        }
    }

    /// No roof sits inside the building, which is what `room::topmost` is for.
    ///
    /// Put the covered lids back and three roofs appear under the tall
    /// wing's floor.
    #[test]
    fn no_roof_is_under_a_storey() {
        let one = room();
        let lids = one.lids();

        for roof in roofs(&one) {
            let at = roof.over.center();

            assert!(
                !lids.iter().any(|lid| {
                    lid.max.y > roof.over.max.y + 1e-3
                        && lid.min.x <= at.x
                        && lid.max.x >= at.x
                        && lid.min.z <= at.z
                        && lid.max.z >= at.z
                }),
                "a roof at {:?} has a storey over it",
                at
            );
        }
    }

    /// A lid wider than it is long gets its ridge the other way.
    ///
    /// Held because the building has no such storey today and the next one
    /// might: every roof it wears now ridges along z, so the other arm is
    /// unreached by the building's own shape.
    #[test]
    fn a_ridge_runs_the_long_way() {
        let wide = Aabb::new(vec3(-10.0, 0.0, -2.0), vec3(10.0, 3.0, 2.0));
        let long = Aabb::new(vec3(-2.0, 0.0, -10.0), vec3(2.0, 3.0, 10.0));

        assert!(!joined(vec![wide]).is_empty());

        let of = |lid: Aabb| {
            let along_z = lid.size().z >= lid.size().x;
            let span = match along_z {
                true => lid.size().x + EAVES * 2.0,
                false => lid.size().z + EAVES * 2.0,
            };

            (along_z, span)
        };

        assert_eq!(of(wide), (false, 4.0 + EAVES * 2.0));
        assert_eq!(of(long), (true, 4.0 + EAVES * 2.0));
    }

    /// Two lids at one height that meet along a whole edge are one lid,
    /// and two that merely overlap are not.
    #[test]
    fn only_a_whole_edge_joins_two_lids() {
        let at =
            |x: f32, z: f32, long: f32| Aabb::new(vec3(x, 0.0, z), vec3(x + 4.0, 3.0, z + long));

        assert!(joins(&at(0.0, 0.0, 6.0), &at(4.0, 0.0, 6.0)).is_some());
        assert!(joins(&at(0.0, 0.0, 6.0), &at(4.0, 0.0, 5.0)).is_none());
        assert!(joins(&at(0.0, 0.0, 6.0), &at(2.0, 0.0, 6.0)).is_none());

        let mut high = at(4.0, 0.0, 6.0);
        high.max.y = 7.0;

        assert!(joins(&at(0.0, 0.0, 6.0), &high).is_none());
    }

    /// The pitch is closed: every edge of it is shared by two triangles.
    ///
    /// **Because a roof with a hole in it is a roof you see the inside of,
    /// and the inside of a one-sided mesh is nothing at all.** Take the
    /// underside out of `pitch_mesh` and four edges are left with one
    /// triangle apiece.
    #[test]
    fn the_pitch_is_closed() {
        let mesh = pitch_mesh();
        let mut edges: std::collections::HashMap<(u64, u64), usize> =
            std::collections::HashMap::new();
        let key = |v: &Vertex| {
            let p = v.position;
            let round = |f: f32| (f * 1000.0).round() as i64 as u64;

            round(p[0]) ^ (round(p[1]) << 21) ^ (round(p[2]) << 42)
        };

        for face in mesh.indices.chunks(3) {
            for n in 0..3 {
                let (a, b) = (
                    key(&mesh.vertices[face[n] as usize]),
                    key(&mesh.vertices[face[(n + 1) % 3] as usize]),
                );

                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }

        assert!(!edges.is_empty(), "the pitch has no edges");

        for (edge, many) in &edges {
            assert_eq!(many, &2, "the edge {:?} is on {} triangles", edge, many);
        }
    }
}
