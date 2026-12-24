// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Nocturnus {1}{B}{B}
//! Creature — Horror, 2/2
//!
//! Whenever an opponent discards a card, this creature gets +2/+2 and gains fear until end of turn.
//! (It can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 5c16b91f6670, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalNocturnus
    .abilities(&[
        Ability::triggered(&Trigger::discards(each_opponent())).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FEAR),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
