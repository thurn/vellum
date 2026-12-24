// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Geists {2}{U}{R}
//! Creature — Spirit, 1/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread bdc602023b66, rulings, ui): `just set debt` says what is left to settle.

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
