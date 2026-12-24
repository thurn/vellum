// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeromoeba {3}{U}
//! Creature — Elemental Beast, 2/4
//!
//! Flying
//! Discard a card: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 0bf89204b2bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aeromoeba
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
