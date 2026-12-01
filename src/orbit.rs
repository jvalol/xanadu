//! A ring round the world, and where a thing on it is at a given hour. Spec
//! 0138.
//!
//! **A thing that goes round the world is at a place and not in a
//! direction.** The moon was a direction hung off your eye at a share of
//! what the camera could see, so it walked with you, could not pass behind
//! the planet, and grew to the size of a county the moment you flew. Every
//! fade it had was standing in for a planet it was never behind.
//!
//! **One account of what an orbit is**, because the camera gets to ride one
//! too and two rings worked out in two places are two rings that come apart.

use std::f32::consts::TAU;

use glam::{vec3, Vec3};

/// A ring round the world's middle.
pub struct Orbit {
    /// How far out it stands, from [`crate::world::middle`].
    pub high: f32,
    /// How far the ring leans off the plane through the poles.
    ///
    /// **Through the poles and not round the equator.** The arcade stands on
    /// this world's pole, so a body in the equatorial plane sits on your
    /// horizon all day and never rises. A circle through the poles is the
    /// path `moon::at` already drew and the reason the moon rises and sets
    /// over the garden at all.
    ///
    /// The lean takes it off the exact pole, so nothing has to pass through
    /// the zenith of the one place everybody stands.
    pub lean: f32,
    /// How many of the garden's own days one lap takes.
    pub laps: f32,
    /// Where on the ring it starts, as a share of a lap.
    pub from: f32,
}

/// How far round a thing on `ring` has got by `since`, in laps.
///
/// **Off the clock and not off the hour.** `garden::hour` wraps at every
/// day, so a ring taking more than a day a lap divided a sawtooth and
/// jumped backwards at each midnight. At one lap a day the two are the
/// same number, cosine and sine not caring which turn they are on, which
/// is why the moon never noticed.
pub fn round_so_far(ring: &Orbit, since: f32) -> f32 {
    (since / crate::garden::day() + crate::garden::OPENS_AT) / ring.laps.max(1e-6) + ring.from
}

/// Which way out from the middle a thing on `ring` lies at `since`.
pub fn way(ring: &Orbit, since: f32) -> Vec3 {
    let turn = round_so_far(ring, since) * TAU;

    vec3(turn.cos(), turn.sin(), ring.lean).normalize_or(Vec3::Y)
}

/// And where that puts it.
pub fn rides(ring: &Orbit, since: f32) -> Vec3 {
    crate::world::middle() + way(ring, since) * ring.high
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring() -> Orbit {
        Orbit {
            high: 700.0,
            lean: -0.34,
            laps: 1.0,
            from: 0.5,
        }
    }

    /// Spec 0138: an orbit puts a thing at its own radius from the world's
    /// middle, wherever in its lap it is.
    ///
    /// **Which is the whole of what a ring is for.** The thing it replaces
    /// measured everything off your eye, so the moon's distance was a
    /// property of where you were standing.
    #[test]
    fn a_thing_in_orbit_keeps_its_distance() {
        let ring = ring();

        for step in 0..64 {
            let since = step as f32 / 64.0 * crate::garden::day();
            let out = rides(&ring, since).distance(crate::world::middle());

            assert!(
                (out - ring.high).abs() < 1e-2,
                "a lap stands {} out at {} where the ring is {}",
                out,
                since,
                ring.high
            );
        }
    }

    /// Spec 0138: a lap comes back to where it started, and goes round once
    /// in its own time.
    ///
    /// **The second half is what the first does not say.** A ring that never
    /// moved would come back to itself at every hour there is, so this also
    /// asks that it is somewhere else halfway round.
    #[test]
    fn a_lap_comes_back_to_itself() {
        let ring = ring();
        let day = crate::garden::day();
        let (start, back) = (rides(&ring, 0.0), rides(&ring, day));
        let half = rides(&ring, day * 0.5);

        assert!(
            start.distance(back) < 1e-1,
            "a lap starts at {} and comes back to {}",
            start,
            back
        );
        assert!(
            start.distance(half) > ring.high,
            "halfway round is {} from the start, where the ring is {} out",
            start.distance(half),
            ring.high
        );
    }

    /// Spec 0138: a slower ring takes longer to get round.
    #[test]
    fn a_ring_that_laps_slower_is_further_behind() {
        let day = crate::garden::day();
        let quick = ring();
        let slow = Orbit {
            laps: 4.0,
            ..ring()
        };

        assert!(
            rides(&quick, day * 0.25).distance(rides(&slow, day * 0.25)) > 1.0,
            "two rings a quarter of a day in are in the same place"
        );

        // **And it keeps going round at every hour**, which is the half
        // that was wrong. The turn came off `garden::hour`, which wraps at
        // every day, so a four day lap divided a sawtooth and jumped back
        // to the start at each midnight. At one lap a day the two agree,
        // cosine not caring which turn it is on, so the moon never showed
        // it.
        let mut was = round_so_far(&slow, 0.0);

        for step in 1..=200 {
            let since = step as f32 / 200.0 * day * 6.0;
            let now = round_so_far(&slow, since);

            assert!(
                now > was,
                "a four day lap is {} laps round at {} and was {} before it",
                now,
                since,
                was
            );

            was = now;
        }

        // and six days of a four day lap is a lap and a half
        let laps = round_so_far(&slow, day * 6.0) - round_so_far(&slow, 0.0);

        assert!(
            (laps - 1.5).abs() < 1e-3,
            "six days of a four day lap is {} laps",
            laps
        );
    }
}
