// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Tusks {U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and becomes a green Elephant with base
//! power and toughness 3/3.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfTusks
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN),
                Modification::SetSubtype(Subtype::Elephant),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
