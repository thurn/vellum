// Generated from the card store by `just card header`: notes go below the end marker.
//! Nef-Crop Entangler {1}{R}
//! Creature — Human Warrior, 2/1
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! You may exert this creature as it attacks. When you do, it gets +1/+2 until end of turn. (An
//! exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Phase draft fe6165ea71e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NefCropEntangler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
