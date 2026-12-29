// Generated from the card store by `just card header`: notes go below the end marker.
//! Imprison {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever a player activates an ability of enchanted creature with {T} in its activation cost
//! that isn't a mana ability, you may pay {1}. If you do, counter that ability. If you don't,
//! destroy this Aura.
//! Whenever enchanted creature attacks or blocks, you may pay {1}. If you do, tap the creature,
//! remove it from combat, and creatures it was blocking that had become blocked by only that
//! creature this combat become unblocked. If you don't, destroy this Aura.
// End of the generated card header.

use crate::prelude::*;

static ACTIVATES: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesAbility)),
    vellum_card::Subject::AttachedTo,
);

static BLOCKS: Trigger = Trigger::of(
    TriggerEvent::Blocks { what: None },
    vellum_card::Subject::AttachedTo,
);

static REMOVE: Effect = Effect::Keyword(&KeywordEffect::RemoveFromCombatUnblocking(
    Objects::AttachedTo,
));

pub static CARD: CardDef = Printed::Imprison
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&ACTIVATES)
            .only_if(&Condition::ActivationCostHasTap)
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_else(
                    if_you_do(),
                    &counter(Objects::TriggeredOn),
                    &destroy(this()),
                ),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo).also(&BLOCKS)
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_else(
                if_you_do(),
                &sequence(&[Effect::Tap(Objects::AttachedTo), REMOVE]),
                &destroy(this()),
            ),
        ])),
    ])
    .card();
