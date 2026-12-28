// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Mutant Mechanic {3}{U}
//! Legendary Creature — Mutant Ninja Turtle, 3/5
//!
//! {T}: Put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes
//! a 0/0 Robot creature in addition to its other types. Activate only as a sorcery.
//! Whenever an artifact you control is put into a graveyard from the battlefield, if it had
//! counters on it, put those counters on up to one target artifact or creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "An artifact you control is put into a graveyard from the battlefield", which is to die
/// ([CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004)). The death looks back at the
/// artifact as it last existed, counters and all.
const ARTIFACT_LOST: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DonatelloMutantMechanic
    .abilities(&[
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                if_then(
                    Condition::Not(&Condition::Is(target(), Filter::Types(Types::CREATURE))),
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Robot),
                        ],
                        Duration::Indefinite,
                    ),
                ),
            ])),
        Ability::triggered(&ARTIFACT_LOST)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DON: &str = Card::DonatelloMutantMechanic;
    const PLATE: &str = Card::CommandersPlate;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an artifact that is no creature becomes a 0/0 Robot with three counters")
            .interaction(&[Card::CommandersPlate])
            .battlefield(P0, &[DON, PLATE])
            .actions(&[
                ME.activates(DON, 0),
                Resolve,
                ME.creature(PLATE, true),
                ME.has_subtype(PLATE, Subtype::Robot, true),
                ME.pt(PLATE, 3, 3),
            ]),
        Scenario::new("the counters of a destroyed artifact move to Donatello")
            .interaction(&[Card::CommandersPlate, Card::LightningBolt])
            .battlefield(P0, &[DON, PLATE, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(DON, 0),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(PLATE),
                ME.target_count(1),
                Resolve,
                ME.counters(DON, CounterKind::PlusOne, 3),
            ]),
    ];
}
