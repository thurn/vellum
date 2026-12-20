// Generated from the card store by `just card header`: notes go below the end marker.
//! Beetleform Mage {1}{G}{U}
//! Creature — Human Insect Wizard, 2/2
//!
//! {G}{U}: This creature gets +2/+2 and gains flying until end of turn. Activate only once each
//! turn.
// End of the generated card header.
// Phase draft 991930b1e55a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeetleformMage
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{U}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
