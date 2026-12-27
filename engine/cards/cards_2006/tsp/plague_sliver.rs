// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Sliver {2}{B}{B}
//! Creature — Sliver, 5/5
//!
//! All Slivers have "At the beginning of your upkeep, this permanent deals 1 damage to you."
// End of the generated card header.
// Provisional (unread 1dcfc88bafdc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
