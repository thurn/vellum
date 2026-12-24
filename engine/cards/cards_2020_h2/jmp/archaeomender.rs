// Generated from the card store by `just card header`: notes go below the end marker.
//! Archaeomender {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! When this creature enters, return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 011e3125c5a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Archaeomender
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
