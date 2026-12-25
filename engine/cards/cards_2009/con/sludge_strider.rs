// Generated from the card store by `just card header`: notes go below the end marker.
//! Sludge Strider {1}{W}{U}{B}
//! Artifact Creature — Insect, 3/3
//!
//! Whenever another artifact you control enters or leaves the battlefield, you may pay {1}. If you
//! do, target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 1f3f690f0444, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);
static JOINED_EFFECT_1: Effect = sequence(&[
    may_pay(you(), mana("{1}")),
    if_then(
        if_you_do(),
        &sequence(&[lose_life(target_player(), 1), gain_life(you(), 1)]),
    ),
]);
const EVENT_TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SludgeStrider
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::player())
            .effect(&JOINED_EFFECT_1),
        Ability::triggered(&EVENT_TRIGGER_2)
            .target(&TargetSpec::player())
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop, Join::And]),
        Wording::of(1).joined(&[Join::Stop, Join::And]),
    ])
    .card();
