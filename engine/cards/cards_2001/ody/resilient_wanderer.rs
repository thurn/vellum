// Generated from the card store by `just card header`: notes go below the end marker.
//! Resilient Wanderer {2}{W}{W}
//! Creature — Human Nomad, 2/3
//!
//! First strike
//! Discard a card: This creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 280765003796, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResilientWanderer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
