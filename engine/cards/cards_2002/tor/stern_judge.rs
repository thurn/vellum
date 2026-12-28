// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Judge {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {T}: Each player loses 1 life for each Swamp they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternJudge
    .abilities(&[Ability::activated(Cost::TAP).effect(&for_each_player(
        each_player(),
        &Effect::LoseLife {
            player: that_player(),
            amount: Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Subtype(Subtype::Swamp),
            )),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
