// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadows of the Past {1}{B}
//! Enchantment
//!
//! Whenever a creature dies, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
//! {4}{B}: Each opponent loses 2 life and you gain 2 life. Activate only if there are four or more
//! creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread 5a043801c398, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowsOfThePast
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{4}{B}")))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
            ])),
    ])
    .card();
