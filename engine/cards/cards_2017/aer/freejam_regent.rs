// Generated from the card store by `just card header`: notes go below the end marker.
//! Freejam Regent {4}{R}{R}
//! Creature — Cat Dragon, 4/4
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Flying
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft a73a27162f28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreejamRegent
    .keywords(Keywords::FLYING.union(Keywords::IMPROVISE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
