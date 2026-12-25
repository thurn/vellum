// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Scrapper {3}{G}
//! Creature — Human Berserker, 3/2
//!
//! When this creature enters, if {R} was spent to cast it, it gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 19466d982b60, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulScrapper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{R}")))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
