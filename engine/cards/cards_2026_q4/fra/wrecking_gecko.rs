// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Gecko {4}{G}
//! Artifact Creature — Lizard Construct, 5/5
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! {6}{G}{G}: This creature gets +4/+4 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 934c375c7d22: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingGecko
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::mana(mana("{6}{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
