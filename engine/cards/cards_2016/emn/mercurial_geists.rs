// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Geists {2}{U}{R}
//! Creature — Spirit, 1/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft bdc602023b66: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MercurialGeists
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
