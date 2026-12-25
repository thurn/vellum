// Generated from the card store by `just card header`: notes go below the end marker.
//! Elanor Gardner {3}{G}
//! Legendary Creature — Halfling Scout, 2/4
//!
//! When Elanor enters, create a Food token.
//! At the beginning of your end step, if you sacrificed a Food this turn, you may search your
//! library for a basic land card, put that card onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static A_FOOD: Filter = Filter::Subtype(Subtype::Food);

pub static CARD: CardDef = Printed::ElanorGardner
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::SacrificedThisTurn(Players::You, &A_FOOD))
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
            )),
    ])
    .card()
    .creating(&[&FOOD]);
