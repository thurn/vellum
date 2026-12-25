// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Eavesdropper {3}{G}
//! Creature — Elephant Detective, 3/3
//!
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! Whenever you draw your second card each turn, this creature gets +1/+1 and gains vigilance until
//! end of turn.
// End of the generated card header.
// Provisional (unread 81bb707b1bcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::LoxodonEavesdropper
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
