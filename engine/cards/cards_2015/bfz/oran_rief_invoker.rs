// Generated from the card store by `just card header`: notes go below the end marker.
//! Oran-Rief Invoker {1}{G}
//! Creature — Human Shaman, 2/2
//!
//! {8}: This creature gets +5/+5 and gains trample until end of turn.
// End of the generated card header.
// Phase draft a1deb049105a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OranRiefInvoker
    .abilities(
        &[Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
