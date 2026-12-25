// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbid Hunger {4}{B}{B}
//! Sorcery
//!
//! Morbid Hunger deals 3 damage to any target. You gain 3 life.
//! Flashback {7}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 6455d1a26303, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorbidHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{B}{B}"),
        parts: &[],
    }])
    .card();
