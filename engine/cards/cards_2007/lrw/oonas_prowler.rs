// Generated from the card store by `just card header`: notes go below the end marker.
//! Oona's Prowler {1}{B}
//! Creature — Faerie Rogue, 3/1
//!
//! Flying
//! Discard a card: This creature gets -2/-0 until end of turn. Any player may activate this
//! ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OonasProwler
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .any_player()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
