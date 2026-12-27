// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Hellion {4}{R}
//! Creature — Hellion, 4/4
//!
//! Trample
//! When this creature enters, it deals 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread afa02eaaae8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderHellion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
