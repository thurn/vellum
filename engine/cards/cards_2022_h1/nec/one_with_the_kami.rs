// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Kami {3}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! Whenever enchanted creature or another modified creature you control dies, create X 1/1
//! colorless Spirit creature tokens, where X is that creature's power. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithTheKami
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
