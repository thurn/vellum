// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Fire {R}{W}
//! Instant
//!
//! Sacred Fire deals 2 damage to any target and you gain 2 life.
//! Flashback {4}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread d417b7713f51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            gain_life(you(), 2),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}{W}"),
        parts: &[],
    }])
    .card();
