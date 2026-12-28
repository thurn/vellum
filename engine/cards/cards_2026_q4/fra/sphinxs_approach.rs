// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Approach {1}{U}{U}
//! Instant
//!
//! Draw two cards. Then you may exile this spell and four cards named Sphinx's Approach from your
//! graveyard. If you do, search your library for a Sphinx creature card, put it onto the
//! battlefield, then shuffle.
//! A deck can have any number of cards named Sphinx's Approach.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COPIES: CostPart = CostPart::exile(4, Zone::Graveyard, Filter::Named(Card::SphinxsApproach));

pub static CARD: CardDef = Printed::SphinxsApproach
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 2),
            Effect::MayPay {
                player: you(),
                cost: Cost::part(&COPIES),
            },
            if_then(
                Condition::Did,
                &sequence(&[
                    exile(this()),
                    search(
                        you(),
                        Filter::All(&[creature(), Filter::Subtype(Subtype::Sphinx)]),
                        Found::OntoBattlefield,
                    ),
                ]),
            ),
        ])),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
