// Generated from the card store by `just card header`: notes go below the end marker.
//! Airbender Ascension {1}{W}
//! Enchantment
//!
//! When this enchantment enters, airbend up to one target creature.
//! Whenever a creature you control enters, put a quest counter on this enchantment.
//! At the beginning of your end step, if this enchantment has four or more quest counters on it,
//! exile up to one target creature you control, then return it to the battlefield under its owner's
//! control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const FOUR_QUEST_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(this(), CounterKind::Quest),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::AirbenderAscension
    .abilities(&[
        when_enters(&airbend(target()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature())),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
        ))
        .effect(&add_counters(this(), CounterKind::Quest, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&FOUR_QUEST_COUNTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
    ])
    .card();
