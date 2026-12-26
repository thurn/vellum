// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Approach {2}{R}
//! Sorcery
//!
//! Dragon's Approach deals 3 damage to each opponent. You may exile this spell and four cards named
//! Dragon's Approach from your graveyard. If you do, search your library for a Dragon creature
//! card, put it onto the battlefield, then shuffle.
//! A deck can have any number of cards named Dragon's Approach.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COPIES: CostPart = CostPart::exile(4, Zone::Graveyard, Filter::Named(Card::DragonsApproach));

pub static CARD: CardDef = Printed::DragonsApproach
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            deal_damage_to(each_opponent(), 3),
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
                        Filter::All(&[creature(), Filter::Subtype(Subtype::Dragon)]),
                        Found::OntoBattlefield,
                    ),
                ]),
            ),
        ])),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
