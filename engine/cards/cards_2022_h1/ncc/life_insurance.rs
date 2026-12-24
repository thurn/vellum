// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Insurance {3}{W}{B}
//! Enchantment
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Whenever a nontoken creature dies, you lose 1 life and create a Treasure token.
// End of the generated card header.
// Provisional (unread 10ebcd4226bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::LifeInsurance
    .abilities(&[
        Ability::EXTORT,
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(you(), 1),
                create_tokens(you(), &TREASURE, 1),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);
