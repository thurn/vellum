// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Wind Mage {2}{U}
//! Creature — Bird Wizard, 2/2
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3b4b342fd103, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::AvenWindMage
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            ),
        ])
        .card();
