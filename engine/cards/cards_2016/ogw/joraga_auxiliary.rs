// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Auxiliary {1}{G}{W}
//! Creature — Elf Soldier Ally, 2/3
//!
//! {4}{G}{W}: Support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoragaAuxiliary
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}{W}")))
        .target(
            &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
