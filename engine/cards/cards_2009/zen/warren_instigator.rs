// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Instigator {R}{R}
//! Creature — Goblin Berserker, 1/1
//!
//! Double strike
//! Whenever this creature deals damage to an opponent, you may put a Goblin creature card from your
//! hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 95544b4eaa9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarrenInstigator
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Goblin),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
