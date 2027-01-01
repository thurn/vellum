// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf's Sanction {1}{U}{R}
//! Sorcery
//!
//! Gandalf's Sanction deals X damage to target creature, where X is the number of instant and
//! sorcery cards in your graveyard. Excess damage is dealt to that creature's controller instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of instant and sorcery cards in your graveyard."
const SPELLS: Amount = Amount::Count(&cards_in(Zone::Graveyard, &you(), instant_or_sorcery()));

pub static CARD: CardDef = Printed::GandalfsSanction
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageExcess {
            to: Recipients::Permanents(target()),
            amount: SPELLS,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
