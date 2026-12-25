// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Ambition {1}{B}
//! Enchantment
//!
//! When this enchantment enters, target opponent sacrifices a creature of their choice.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread 81a192bedb2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Cartouche),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrialOfAmbition
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::Types(Types::CREATURE),
                1,
            )),
        Ability::triggered(&TRIGGER_0).effect(&return_to_hand(this())),
    ])
    .card();
