// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Obstructionist {2}{U}
//! Creature — Bird Wizard, 3/1
//!
//! Flash
//! Flying
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
//! When you cycle this card, counter target activated or triggered ability you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleObstructionist
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::cycling(mana("{2}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&counter(target())),
    ])
    .card();
