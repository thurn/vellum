// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to the Light Realms {7}{W}{W}
//! Sorcery
//!
//! Return all nonland permanent cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnToTheLightRealms
    .abilities(&[
        Ability::spell().effect(&put_onto_battlefield(&onto_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]),
        )))),
    ])
    .card();
