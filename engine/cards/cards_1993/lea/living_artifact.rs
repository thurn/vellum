// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Artifact {G}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Whenever you're dealt damage, put that many vitality counters on this Aura.
//! At the beginning of your upkeep, you may remove a vitality counter from this Aura. If you do,
//! you gain 1 life.
// End of the generated card header.
// Provisional (unread 49def0429165, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Vitality,
                count: Amount::Carried,
            },
        ),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::Vitality, 1)),
            if_then(Condition::Did, &gain_life(you(), 1)),
        ])),
    ])
    .card();
