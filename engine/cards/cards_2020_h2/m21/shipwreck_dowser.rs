// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Dowser {3}{U}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, return target instant or sorcery card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckDowser
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
