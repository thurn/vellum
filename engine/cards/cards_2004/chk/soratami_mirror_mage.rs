// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Mirror-Mage {3}{U}
//! Creature — Moonfolk Wizard, 2/1
//!
//! Flying
//! {3}, Return three lands you control to their owner's hand: Return target creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiMirrorMage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: land(),
                other: false,
                measure: Measure::Count(3),
            },
        )],
    ))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
