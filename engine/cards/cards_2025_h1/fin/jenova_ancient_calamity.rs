// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenova, Ancient Calamity {2}{B}{G}
//! Legendary Creature — Alien, 1/5
//!
//! At the beginning of combat on your turn, put a number of +1/+1 counters equal to Jenova's power
//! on up to one other target creature. That creature becomes a Mutant in addition to its other
//! types.
//! Whenever a Mutant you control dies during your turn, you draw cards equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const MUTANT_YOU_CONTROL_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[Filter::Subtype(Subtype::Mutant), yours()])),
);

pub static CARD: CardDef = Printed::JenovaAncientCalamity
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Power(Objects::This),
                },
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Mutant)],
                    Duration::Indefinite,
                ),
            ])),
        MUTANT_YOU_CONTROL_DIES
            .while_(&Condition::TurnOf(Players::You))
            .effect(&Effect::Draw {
                player: Players::You,
                count: Amount::Power(Objects::TriggeredOn),
            }),
    ])
    .card();
