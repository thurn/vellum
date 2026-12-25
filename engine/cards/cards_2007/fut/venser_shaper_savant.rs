// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, Shaper Savant {2}{U}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When Venser enters, return target spell or permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread d713123947f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenserShaperSavant
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();
