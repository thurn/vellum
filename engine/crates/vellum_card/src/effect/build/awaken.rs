//! The spell ability of awaken.

use super::{add_counters, modify, nth_target, sequence};
use crate::{
    Amount, CounterKind, Duration, Effect, Keywords, Modification, Objects, Subtype, Types,
};

const BECOMES: &[Modification] = &[
    Modification::AddTypes(Types::CREATURE),
    // "It's still a land" retains even prior creature types (see CR 205.1b).
    Modification::AddSubtype(Subtype::Elemental),
    Modification::AddKeywords(Keywords::HASTE),
    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
];

// Sequence borrows its instructions for the life of the definition. Share the pairs for
// the printed awaken numbers and the land as the first, second or third target.
const fn steps(spec: u8, n: u8) -> [Effect; 2] {
    let land = nth_target(spec);
    [
        add_counters(land, CounterKind::PlusOne, n),
        modify(land, BECOMES, Duration::Indefinite),
    ]
}

static PAIRS: [[[Effect; 2]; 11]; 3] = {
    let mut pairs = [[steps(0, 0); 11]; 3];
    let mut spec = 0;
    while spec < 3 {
        let mut n = 0;
        while n <= 10 {
            pairs[spec as usize][n as usize] = steps(spec, n);
            n += 1;
        }
        spec += 1;
    }
    pairs
};

/// [CR 702.113a](https://yawgatog.com/resources/magic-rules/#R702113a): "If this spell’s
/// awaken cost was paid, put N +1/+1 counters on target land you control. That land becomes
/// a 0/0 Elemental creature with haste. It’s still a land."
///
/// Use under the paid condition. The land must be one of the first three target
/// specifications and the printed count at most ten.
pub const fn awaken_land(land: Objects, n: u8) -> Effect {
    let Objects::Target(spec) = land else {
        panic!("awaken needs a land target");
    };
    sequence(&PAIRS[spec.index()][n as usize])
}
