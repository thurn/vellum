// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Chronarch {3}{U}{R}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, return target instant or sorcery card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 2d0cd94afa34, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetChronarch
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
