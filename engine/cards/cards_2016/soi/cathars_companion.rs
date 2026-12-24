// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathar's Companion {2}{W}
//! Creature — Dog, 3/1
//!
//! Whenever you cast a noncreature spell, this creature gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread b7314df93855, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharsCompanion
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
