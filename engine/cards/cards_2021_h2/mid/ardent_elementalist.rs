// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardent Elementalist {3}{R}
//! Creature — Human Shaman, 2/1
//!
//! When this creature enters, return target instant or sorcery card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread e8ca3441b730, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentElementalist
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
