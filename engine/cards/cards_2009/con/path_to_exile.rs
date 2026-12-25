// Generated from the card store by `just card header`: notes go below the end marker.
//! Path to Exile {W}
//! Instant
//!
//! Exile target creature. Its controller may search their library for a basic land card, put that
//! card onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::PathToExile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            may(
                controller_of(target()),
                &search(
                    controller_of(target()),
                    BASIC_LAND,
                    Found::OntoBattlefieldTapped,
                ),
            ),
        ]))])
    .card();
