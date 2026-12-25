// Generated from the card store by `just card header`: notes go below the end marker.
//! Betrayal {U}
//! Enchantment — Aura
//!
//! Enchant creature an opponent controls
//! Whenever enchanted creature becomes tapped, you draw a card.
// End of the generated card header.
// Provisional (unread 0f3f35683c50, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Betrayal
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();
