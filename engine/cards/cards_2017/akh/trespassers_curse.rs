// Generated from the card store by `just card header`: notes go below the end marker.
//! Trespasser's Curse {1}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1
//! life.
// End of the generated card header.

use crate::prelude::*;
const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::Enchanted),
    ])),
);

pub static CARD: CardDef = Printed::TrespassersCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&ENTERS).effect(&sequence(&[
            lose_life(Players::Enchanted, 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
