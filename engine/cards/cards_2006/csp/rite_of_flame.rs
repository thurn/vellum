// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Flame {R}
//! Sorcery
//!
//! Add {R}{R}, then add {R} for each card named Rite of Flame in each graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfFlame
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
        add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Count(&Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Named("Rite of Flame"),
            }),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
