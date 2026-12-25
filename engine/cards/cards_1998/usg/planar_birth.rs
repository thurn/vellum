// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Birth {1}{W}
//! Sorcery
//!
//! Return all basic land cards from all graveyards to the battlefield tapped under their owners'
//! control.
// End of the generated card header.
// Provisional (unread b5d811c1ebb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PlanarBirth
    .abilities(&[Ability::spell().effect(&put_onto_battlefield(&PutOnto {
        tapped: true,
        ..onto_battlefield(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        })
    }))])
    .card();
