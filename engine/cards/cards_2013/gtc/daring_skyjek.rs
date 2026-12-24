// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Skyjek {1}{W}
//! Creature — Human Knight, 3/1
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gains
//! flying until end of turn.
// End of the generated card header.
// Provisional (unread 50b2309373f1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringSkyjek
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
