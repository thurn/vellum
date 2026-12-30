// Generated from the card store by `just card header`: notes go below the end marker.
//! Thawing Glaciers
//! Land
//!
//! This land enters tapped.
//! {1}, {T}: Search your library for a basic land card, put that card onto the battlefield tapped,
//! then shuffle. Return this land to its owner's hand at the beginning of the next cleanup step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThawingGlaciers
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            delay_with(2, this()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Cleanup, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
