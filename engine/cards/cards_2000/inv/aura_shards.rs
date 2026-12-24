// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Shards {1}{G}{W}
//! Enchantment
//!
//! Whenever a creature you control enters, you may destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 35fa6956f199, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AuraShards
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
