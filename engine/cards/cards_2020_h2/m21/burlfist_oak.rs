// Generated from the card store by `just card header`: notes go below the end marker.
//! Burlfist Oak {2}{G}{G}
//! Creature — Treefolk, 2/3
//!
//! Whenever you draw a card, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread d1244caeb153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurlfistOak
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
