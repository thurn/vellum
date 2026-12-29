// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Goblin, Nemesis {2}{B}{R}
//! Legendary Creature — Goblin Human Villain, 3/3
//!
//! Flying
//! Whenever you discard a nonland card, put a +1/+1 counter on target Goblin you control.
//! Whenever you discard a land card, create a tapped Treasure token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GreenGoblinNemesis
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Discards,
                Subject::A(Filter::Not(&Filter::Types(Types::LAND))),
            )
            .whose(Players::You),
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Goblin), yours()]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Discards, Subject::A(land())).whose(Players::You),
        )
        .effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
