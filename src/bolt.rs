//! The bolt itself: the channel a strike burns out of the cloud's floor.
//! Spec 0348.
//!
//! Spec 0016 lights the whole cloud from inside when a strike lands, which
//! is what ninety-nine strikes in a hundred look like and was the right
//! thing to build first. This is the hundredth: the one you see, a forked
//! channel standing between the cloud and the ground.
//!
//! **Geometry and not a picture.** Spec 0016 turned down a bright patch on
//! the sky because a texture's alpha in this engine is a stencil rather
//! than a blend, so a soft-edged patch comes out as a disc with a rim. That
//! reasoning is about textured alpha and says nothing about a mesh that
//! glows, which is what this is: thin crossed quads with light of their own.

use blitzkit::mesh::{MeshData, Vertex};
use glam::{vec3, Vec3};

/// How wide the channel is where it leaves the cloud, and where it lands.
///
/// A real bolt is a few centimetres across and is seen because it is far
/// brighter than anything else, not because it is wide. A few centimetres
/// at two hundred metres is a tenth of a pixel, so this is as thin as it
/// can be and still be drawn: at the far end of a near strike it comes out
/// around two pixels.
pub const WIDE_ABOVE: f32 = 2.6;
pub const WIDE_BELOW: f32 = 1.1;

/// How far the channel wanders off the straight line between its ends, as
/// a share of how tall it is.
pub const WANDERS: f32 = 0.09;

/// How many pieces the main channel is drawn in.
///
/// Fourteen, because what reads as lightning is the kinks: at six the
/// channel is a bent stick, and past twenty the steps are shorter than the
/// channel is wide and it straightens out again.
pub const STEPS: usize = 14;

/// How many forks leave it.
pub const FORKS: usize = 3;

/// The seeds the building keeps a channel for, since a mesh is uploaded
/// once and a strike happens every eleven seconds.
pub const KEPT: u32 = 8;

/// How much of a flash there has to be before the channel is drawn at all.
///
/// **Drawn solid or not at all, rather than faded out.** A channel that
/// fades is a translucent thing, and a translucent thing here writes no
/// depth: the cloud march behind it walks on to the ground and lays a
/// whole storm's worth of cloud over the top, so the bolt goes out
/// entirely. Photographed on 2026-12-24, with the same frame solid and
/// faded side by side.
///
/// What that costs is nothing, because of what the flash does between
/// strokes. `sky::flashing` is three strokes a twentieth of a second
/// apart, and it falls to about a fifth of itself between them, so a
/// channel cut off under this comes back twice. The flicker is the bolt.
pub const SHOWS: f32 = 0.22;

/// How bright the channel is at this much of a flash, if it is drawn.
///
/// Not the flash's own number. A channel at a fifth of its brightness is
/// a grey streak rather than a dim bolt, so what little it dims by is
/// taken off the top: the strokes after the first are a touch softer than
/// the first and still a bolt.
pub fn shows(fade: f32) -> Option<f32> {
    (fade >= SHOWS).then(|| 0.55 + 0.45 * fade.min(1.0))
}

/// Where a strike landed, in the building's own flat coordinates, given
/// where you were standing when it flashed.
///
/// **From where you stood and not from where you are.** A strike's
/// distance is how far off it was from the person who saw it, which is
/// what its thunder is timed by, so the channel has to be put at that
/// distance from that spot. Read off your feet every frame instead, the
/// bolt would slide along beside you for the half second it burns.
pub fn foot(stood: Vec3, strike: &crate::sky::Strike) -> Vec3 {
    vec3(
        stood.x + strike.bearing.cos() * strike.away,
        0.0,
        stood.z + strike.bearing.sin() * strike.away,
    )
}

/// Where that foot is in the world, given where you are in the world.
///
/// **The flat frame in and out again.** `at` out on the ball is a point
/// on a sphere whose middle is a radius under the arcade, and a bearing
/// and a distance are the flat world's terms. Worked without the two
/// turns the bolt went where the sum of a world point and a flat offset
/// lands, which near the arcade is the right answer and 3 kilometres out
/// is a kilometre underground.
pub fn stands(at: Vec3, strike: &crate::sky::Strike) -> Vec3 {
    crate::world::placed(foot(crate::world::flattened(at), strike))
}

/// The channel of the `seed`th bolt, `tall` metres from the cloud's floor
/// to the ground.
///
/// The main channel first and its forks after it, each a line of points
/// from where it starts to where it ends. Worked out from the seed rather
/// than rolled, for the reason [`crate::sky::strike`] is: there is no state
/// to keep and a test can ask about any of them.
///
/// **Both ends are where they belong.** The wander is a walk that is then
/// straightened at the ends, so the top of the channel is under the cloud
/// it came out of and the foot is where the strike landed. A walk left as
/// it falls arrives wherever it arrives, which for a bolt is a foot that
/// misses the thing it struck by thirty metres.
pub fn channel(seed: u32, tall: f32) -> Vec<Vec<Vec3>> {
    let mut rng = (seed.wrapping_mul(0x9E37_79B9) ^ 0x5706_0016) | 1;
    let mut roll = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;

        (rng >> 8) as f32 / 16_777_216.0
    };
    let wander = tall * WANDERS;
    let mut main = Vec::with_capacity(STEPS + 1);
    let mut off = Vec3::ZERO;

    for n in 0..=STEPS {
        let down = n as f32 / STEPS as f32;

        if n > 0 {
            off += vec3(roll() - 0.5, 0.0, roll() - 0.5) * wander;
        }

        main.push(vec3(off.x, tall * (1.0 - down), off.z));
    }

    // and straightened, so the foot lands where the strike did
    let drifted = *main.last().expect("a channel has a foot");

    for (n, point) in main.iter_mut().enumerate() {
        let down = n as f32 / STEPS as f32;

        point.x -= drifted.x * down;
        point.z -= drifted.z * down;
    }

    let mut out = vec![main.clone()];

    for _ in 0..FORKS {
        // from somewhere in the middle of the channel: a fork off the last
        // step is a kink and a fork off the first is a second bolt
        let from = 2 + (roll() * (STEPS as f32 - 4.0)) as usize;
        let steps = 2 + (roll() * 3.0) as usize;
        let mut away = main[from];
        let mut fork = vec![away];
        let out_by = vec3(roll() - 0.5, 0.0, roll() - 0.5).normalize_or(Vec3::X);
        let drop = tall / STEPS as f32;

        for _ in 0..steps {
            away +=
                out_by * drop * (0.5 + roll() * 0.7) + vec3(0.0, -drop * (0.6 + roll() * 0.5), 0.0);
            fork.push(away);
        }

        out.push(fork);
    }

    out
}

/// That channel as something to draw: thin quads, crossed in pairs so the
/// bolt has a width from wherever it is looked at, and facing both ways so
/// it has one from behind as well.
pub fn mesh(seed: u32, tall: f32) -> MeshData {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for (which, line) in channel(seed, tall).iter().enumerate() {
        // a fork is the thinner for being a fork
        let thin = if which == 0 { 1.0 } else { 0.45 };

        for pair in line.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let wide_at = |y: f32| {
                let up = (y / tall).clamp(0.0, 1.0);

                (WIDE_BELOW + (WIDE_ABOVE - WIDE_BELOW) * up) * thin
            };

            for across in [Vec3::X, Vec3::Z] {
                let from_wide = across * wide_at(from.y) * 0.5;
                let to_wide = across * wide_at(to.y) * 0.5;
                let normal = across.cross(Vec3::Y).normalize_or(Vec3::Z).to_array();
                let corners = [
                    from - from_wide,
                    from + from_wide,
                    to + to_wide,
                    to - to_wide,
                ];
                let first = vertices.len() as u32;

                for (n, corner) in corners.iter().enumerate() {
                    vertices.push(Vertex {
                        position: corner.to_array(),
                        normal,
                        uv: [(n == 1 || n == 2) as u8 as f32, (n >= 2) as u8 as f32],
                    });
                }

                // both ways round, because a flat thing with one face is
                // gone from behind and a bolt is looked at from anywhere
                indices.extend_from_slice(&[
                    first,
                    first + 1,
                    first + 2,
                    first,
                    first + 2,
                    first + 3,
                    first,
                    first + 2,
                    first + 1,
                    first,
                    first + 3,
                    first + 2,
                ]);
            }
        }
    }

    MeshData::new(vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0348: the channel stands between the cloud it came out of and
    /// the ground it struck.
    #[test]
    fn a_channel_runs_from_the_cloud_to_the_ground() {
        let tall = 150.0;
        let lines = channel(3, tall);
        let main = &lines[0];

        assert_eq!(
            main.len(),
            STEPS + 1,
            "the channel is drawn in {} pieces",
            STEPS
        );
        assert_eq!(
            main[0],
            vec3(0.0, tall, 0.0),
            "the channel starts somewhere other than under the cloud"
        );

        let foot = *main.last().expect("a foot");

        assert!(
            foot.length() < 1.0e-3,
            "the foot landed {} metres from the strike",
            foot.length()
        );
        // and it goes down the whole way rather than doubling back
        for pair in main.windows(2) {
            assert!(
                pair[1].y < pair[0].y,
                "the channel climbs from {} to {}",
                pair[0].y,
                pair[1].y
            );
        }
    }

    /// Spec 0348: and it wanders on the way, within a bound, which is what
    /// tells a bolt from a wire.
    #[test]
    fn the_channel_wanders_without_wandering_off() {
        let tall = 150.0;
        let main = channel(3, tall).remove(0);
        let furthest = main.iter().fold(0.0_f32, |most, one| {
            most.max(glam::vec2(one.x, one.z).length())
        });

        assert!(
            furthest > tall * 0.01,
            "the channel is a straight wire: it left the line by {} metres",
            furthest
        );
        assert!(
            furthest < tall * WANDERS * 4.0,
            "the channel wandered {} metres off a {} metre drop",
            furthest,
            tall
        );
    }

    /// Spec 0348: the forks leave the channel partway down and end in the
    /// air, which is what a fork does.
    #[test]
    fn the_forks_leave_it_and_end_in_the_air() {
        let tall = 150.0;
        let lines = channel(3, tall);

        assert_eq!(
            lines.len(),
            1 + FORKS,
            "a bolt with the wrong number of forks"
        );

        let main = &lines[0];

        for fork in lines.iter().skip(1) {
            assert!(
                main.contains(&fork[0]),
                "a fork starts somewhere that is not on the channel"
            );

            let ends = *fork.last().expect("a fork has an end");

            assert!(ends.y > 0.0, "a fork reached the ground at {}", ends.y);
            assert!(ends.y < fork[0].y, "a fork went up rather than down");
            assert!(
                fork.len() >= 3,
                "a fork of {} points is a kink rather than a fork",
                fork.len()
            );
        }
    }

    /// Spec 0348: the same seed is the same bolt, and two seeds are two
    /// bolts.
    #[test]
    fn a_seed_is_a_bolt() {
        assert_eq!(
            channel(5, 150.0),
            channel(5, 150.0),
            "one seed drew two bolts"
        );
        assert_ne!(
            channel(5, 150.0),
            channel(6, 150.0),
            "two seeds drew one bolt"
        );

        // and every seed the building keeps makes a bolt worth drawing
        for seed in 0..KEPT {
            let lines = channel(seed, 150.0);

            assert_eq!(lines.len(), 1 + FORKS, "seed {} forked badly", seed);
        }
    }

    /// Spec 0348: the bolt stands at the strike's own bearing and distance
    /// from where you were when it flashed.
    #[test]
    fn the_bolt_stands_where_the_strike_did() {
        let stood = vec3(12.0, 30.0, -4.0);
        let strike = crate::sky::strike(2);
        let foot = foot(stood, &strike);

        assert!(
            (glam::vec2(foot.x - stood.x, foot.z - stood.z).length() - strike.away).abs() < 0.01,
            "the bolt stands {} metres off a strike that was {}",
            glam::vec2(foot.x - stood.x, foot.z - stood.z).length(),
            strike.away
        );
        assert_eq!(foot.y, 0.0, "the bolt's foot is off the ground");

        let round = (foot.z - stood.z).atan2(foot.x - stood.x);

        assert!(
            (round - strike.bearing).abs() < 0.001
                || (round + std::f32::consts::TAU - strike.bearing).abs() < 0.001,
            "the bolt stands at {} radians round and the strike was at {}",
            round,
            strike.bearing
        );
    }

    /// Spec 0348: and it stands on the ground wherever on the ball you
    /// are, rather than under it.
    #[test]
    fn the_bolt_stands_on_the_ground_wherever_you_are() {
        let strike = crate::sky::strike(2);

        for out in [0.0, 500.0, 2_000.0] {
            let you = crate::world::placed(vec3(out, 30.0, -out));
            let foot = crate::world::flattened(stands(you, &strike));

            assert!(
                foot.y.abs() < 0.01,
                "{} metres out the bolt's foot is {} off the ground",
                out,
                foot.y
            );

            let walked = glam::vec2(
                foot.x - crate::world::flattened(you).x,
                foot.z - crate::world::flattened(you).z,
            )
            .length();

            assert!(
                (walked - strike.away).abs() < 0.5,
                "{} metres out the bolt is {} metres off a strike that was {}",
                out,
                walked,
                strike.away
            );
        }
    }

    /// Spec 0348: the channel is drawn solid while a stroke is burning and
    /// not at all between them, which is the flicker.
    #[test]
    fn the_channel_burns_in_strokes() {
        // the top of the first stroke, and the hollow before the second
        assert!(
            shows(1.0).is_some(),
            "the channel is out at the top of the flash"
        );
        assert!(
            shows(0.21).is_none(),
            "the channel is still burning between two strokes"
        );
        assert!(
            shows(0.0).is_none(),
            "the channel is burning with no flash at all"
        );

        // and the strokes it does draw are all of them bright
        let dimmest = shows(SHOWS).expect("a stroke at the line is drawn");

        assert!(
            dimmest > 0.6,
            "the dimmest stroke drawn is at {} of the colour, which is a grey streak",
            dimmest
        );
        assert!(
            shows(1.0).expect("the brightest") > dimmest,
            "every stroke is drawn at one brightness"
        );
    }

    /// Spec 0348: and the flash's own strokes do cross that line twice, so
    /// the flicker is real rather than a number that never happens.
    #[test]
    fn the_flash_crosses_that_line_more_than_once() {
        let mut burning = Vec::new();
        let mut was = false;

        for step in 0..=((crate::sky::FLASHES * 1000.0) as u32) {
            let after = step as f32 / 1000.0;
            let now = shows(crate::sky::flashing(after)).is_some();

            if now && !was {
                burning.push(after);
            }

            was = now;
        }

        assert!(
            burning.len() >= 2,
            "the channel lights {} time(s) in a flash, at {:?}",
            burning.len(),
            burning
        );
    }

    /// Spec 0348: and it is drawn as something with a width from any side,
    /// facing both ways.
    #[test]
    fn the_bolt_is_drawn_from_any_side() {
        let made = mesh(3, 150.0);
        let lines = channel(3, 150.0);
        let pieces: usize = lines.iter().map(|line| line.len() - 1).sum();

        // two quads a piece, crossed, and each of them drawn both ways round
        assert_eq!(
            made.vertices.len(),
            pieces * 2 * 4,
            "a piece of the bolt is not two crossed quads"
        );
        assert_eq!(
            made.indices.len(),
            pieces * 2 * 12,
            "a quad of the bolt is not drawn both ways round"
        );

        // and it is thinner at the ground than at the cloud
        let widest = made
            .vertices
            .iter()
            .filter(|one| one.position[1] > 140.0)
            .fold(0.0_f32, |most, one| most.max(one.position[0].abs()));
        let narrowest = made
            .vertices
            .iter()
            .filter(|one| one.position[1] < 10.0)
            .fold(0.0_f32, |most, one| most.max(one.position[0].abs()));

        assert!(
            widest > narrowest,
            "the bolt is {} wide under the cloud and {} at the ground",
            widest,
            narrowest
        );
    }
}
