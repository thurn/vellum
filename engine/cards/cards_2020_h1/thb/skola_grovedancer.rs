// Generated from the card store by `just card header`: notes go below the end marker.
//! Skola Grovedancer {1}{G}
//! Enchantment Creature — Satyr Druid, 2/2
//!
//! Whenever a land card is put into your graveyard from anywhere, you gain 1 life.
//! {2}{G}: Mill a card. (Put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 1beca223a6ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkolaGrovedancer
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::LAND)),
                )
                .whose(Players::You)
            },
        )
        .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&mill(you(), 1)),
    ])
    .card();
