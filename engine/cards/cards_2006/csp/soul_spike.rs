// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Spike {5}{B}{B}
//! Instant
//!
//! You may exile two black cards from your hand rather than pay this spell's mana cost.
//! Soul Spike deals 4 damage to any target and you gain 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            gain_life(you(), 4),
        ]))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            2,
            Zone::Hand,
            Filter::Colors(Colors::BLACK),
        )],
    }])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
