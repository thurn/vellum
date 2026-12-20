// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Menial {3}{R}
//! Creature — Phyrexian Ogre, 0/4
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft b7566c515d7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreMenial
    .keywords(Keywords::INFECT)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
