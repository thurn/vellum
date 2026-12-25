// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Macabre {1}{B}{B}
//! Creature — Faerie Rogue, 2/2
//!
//! Flying
//! Discard this card: Exile up to two target cards from graveyards.
// End of the generated card header.
// Provisional (unread b7d480fdef05, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieMacabre
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::DISCARD]))
        .in_hand()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&exile(target()))])
    .card();
