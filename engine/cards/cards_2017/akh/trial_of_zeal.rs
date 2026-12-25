// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Zeal {2}{R}
//! Enchantment
//!
//! When this enchantment enters, it deals 3 damage to any target.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread f7cb6e1c2bd5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Cartouche),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrialOfZeal
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::triggered(&TRIGGER_0).effect(&return_to_hand(this())),
    ])
    .card();
