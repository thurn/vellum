//! Generated scenarios of a card that is thrown ([`Effect::Throw`]): each starting position
//! is played once with every throw hitting and once with every throw missing, the release
//! fixed there ([`Scenario::throws`](vellum_scenario::Scenario)), so that what a hit does
//! runs and no scenario leaves its landing to the seed.

use vellum_card::throw::Release;
use vellum_card::{Behavior, CardDef, Effect};

/// The most throws one scenario fixes: more than any generated scenario makes.
const THROWS: usize = 8;

/// One full turn that comes to rest at the middle of the mat, which touches a card on a mat
/// of any size.
const HIT: Release = Release {
    x: 0,
    y: 7500,
    vx: 0,
    vy: -500,
    yaw: 0,
};

/// One full turn released far to the side of the widest mat, so it touches nothing.
const MISS: Release = Release { x: 100_000, ..HIT };

/// The releases to fix the throws of `def` at, one list per scenario of a position, each
/// with the words that name it. A card that is not thrown has one scenario with none fixed.
pub(super) fn releases(def: &CardDef) -> &'static [(&'static str, &'static [Release])] {
    let thrown = def
        .faces
        .iter()
        .flat_map(|face| face.abilities)
        .any(|ability| {
            let Behavior::Data(effect) = ability.body() else {
                return false;
            };
            effect.any(&|instruction| matches!(instruction, Effect::Throw(_)))
        });
    if thrown {
        &[(" hitting", &[HIT; THROWS]), (" missing", &[MISS; THROWS])]
    } else {
        &[("", &[])]
    }
}
