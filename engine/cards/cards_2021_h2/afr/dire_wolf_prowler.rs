// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Wolf Prowler {2}{G}
//! Creature — Wolf, 2/2
//!
//! {1}{G}: This creature gets +2/+2 and gains haste until end of turn. Activate only once each
//! turn.
// End of the generated card header.
// Phase draft a0f30aa56262: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireWolfProwler
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
