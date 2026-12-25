// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrowth Elemental {2}{G}
//! Creature — Elemental, 3/2
//!
//! When this creature enters, put a +1/+1 counter on another target Elemental you control.
//! Whenever another creature you control dies, you gain 1 life. If that creature was an Elemental,
//! put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 5b17e4b30d3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OvergrowthElemental
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Elemental),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Elemental)),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
