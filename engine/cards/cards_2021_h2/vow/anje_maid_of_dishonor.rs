// Generated from the card store by `just card header`: notes go below the end marker.
//! Anje, Maid of Dishonor {2}{B}{R}
//! Legendary Creature — Vampire, 4/5
//!
//! Whenever Anje and/or one or more other Vampires you control enter, create a Blood token. This
//! ability triggers only once each turn. (It's an artifact with "{1}, {T}, Discard a card,
//! Sacrifice this token: Draw a card.")
//! {2}, Sacrifice another creature or a Blood token: Each opponent loses 2 life and you gain 2
//! life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

const VAMPIRES_ENTER: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Vampire), yours()])),
)
.batched();

pub static CARD: CardDef = Printed::AnjeMaidOfDishonor
    .abilities(&[
        Ability::triggered(&VAMPIRES_ENTER)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &BLOOD, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::ANOTHER]),
                Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
            ]))],
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .card()
    .creating(&[&BLOOD]);
