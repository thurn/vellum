// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonspark Reactor {1}{R}
//! Artifact
//!
//! Whenever this artifact or another artifact you control enters, put a charge counter on this
//! artifact.
//! {4}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to
//! target player and that much damage to up to one target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const ARTIFACT_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DragonsparkReactor
    .abilities(&[
        Ability::triggered(&ARTIFACT_ENTERS).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::up_to_one(TargetKind::Permanent, creature()),
            ])
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    Players::Target(SpecIx::new(0)),
                    Objects::Target(SpecIx::new(1)),
                ),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
