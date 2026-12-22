// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Brawler {2}{G}
//! Creature — Snake Warrior, 3/2
//!
//! You may exert this creature as it attacks. When you do, it gets +2/+2 until end of turn. (An
//! exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Phase draft 117959bb95ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoodedBrawler
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
