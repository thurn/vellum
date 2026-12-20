// Generated from the card store by `just card header`: notes go below the end marker.
//! Glintwing Invoker {4}{U}
//! Creature — Human Wizard Mutant, 3/3
//!
//! {7}{U}: This creature gets +3/+3 and gains flying until end of turn.
// End of the generated card header.
// Phase draft 5d223c248e04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintwingInvoker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{7}{U}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
