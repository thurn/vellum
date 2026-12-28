// Generated from the card store by `just card header`: notes go below the end marker.
//! Confusion in the Ranks {3}{R}{R}
//! Enchantment
//!
//! Whenever an artifact, creature, or enchantment enters, its controller chooses target permanent
//! another player controls that shares a card type with it. Exchange control of those permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(
        Types::ARTIFACT
            .union(Types::CREATURE)
            .union(Types::ENCHANTMENT),
    )),
);

pub static CARD: CardDef = Printed::ConfusionInTheRanks
    .abilities(&[Ability::triggered(&ENTERS)
        .target(
            &TargetSpec::permanent(Filter::Any)
                .sharing_card_type_with_that()
                .others_chosen_by_that_player(),
        )
        .effect(&exchange_control(Objects::TriggeredOn, target()))])
    .card();
