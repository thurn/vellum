// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranging Raptors {2}{G}
//! Creature — Dinosaur, 2/3
//!
//! Enrage — Whenever this creature is dealt damage, you may search your library for a basic land
//! card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 8b42bdbc64f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangingRaptors
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ))])
    .card();
