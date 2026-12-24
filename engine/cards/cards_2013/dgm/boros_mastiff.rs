// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Mastiff {1}{W}
//! Creature — Dog, 2/2
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gains
//! lifelink until end of turn. (Damage dealt by a creature with lifelink also causes its controller
//! to gain that much life.)
// End of the generated card header.
// Provisional (unread 9c367316f2a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosMastiff
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))])
    .card();
