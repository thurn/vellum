// Generated from the card store by `just card header`: notes go below the end marker.
//! Fabled Passage
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle. Then if you control four or more lands, untap that land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FabledPassage
    .abilities(
        &[Ability::activated(tap_and_sacrifice()).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                Found::OntoBattlefieldTapped,
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &Effect::Untap(those()),
            ),
        ]))],
    )
    .card();
