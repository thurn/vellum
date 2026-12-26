// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Crowned Hunters {4}{R}{R}
//! Creature — Dinosaur, 5/4
//!
//! Enrage — Whenever this creature is dealt damage, it deals 3 damage to target opponent or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 99cca05ade9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunCrownedHunters
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(3))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
