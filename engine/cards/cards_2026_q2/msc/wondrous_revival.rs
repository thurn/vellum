// Generated from the card store by `just card header`: notes go below the end marker.
//! Wondrous Revival {4}{W}{W}
//! Sorcery
//!
//! Return up to three target Hero creature cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread a9b8d05e4944, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WondrousRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Hero),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
