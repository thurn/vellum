// Generated from the card store by `just card header`: notes go below the end marker.
//! Denry Klin, Editor in Chief {2}{W}{U}
//! Legendary Creature — Cat Advisor, 2/2
//!
//! Denry Klin enters with your choice of a +1/+1, first strike, or vigilance counter on it.
//! Whenever a nontoken creature you control enters, if Denry Klin has counters on it, put the same
//! number of each kind of counter on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_YOURS: Filter = Filter::All(&[creature_you_control(), nontoken()]);
const HAS_COUNTERS: Condition = Condition::Is(Objects::This, with_any_counter());

pub static CARD: CardDef = Printed::DenryKlinEditorInChief
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_choice_of_counters(&[
            CounterKind::PlusOne,
            CounterKind::FirstStrike,
            CounterKind::Vigilance,
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(NONTOKEN_YOURS),
                )
            },
        )
        .only_if(&HAS_COUNTERS)
        .effect(&put_counters_of(this(), Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DENRY: &str = Card::DenryKlinEditorInChief;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Denry Klin gives the counters it last had after leaving")
                .interaction(&[BOLT])
                .permanents(
                    P0,
                    &[Permanent::new(DENRY).counters(CounterKind::PlusOne, 1)],
                )
                .hand(P0, &[BEARS, BOLT])
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Mountain])
                .actions(&[
                    ME.casts(BEARS),
                    Resolve,
                    ME.casts(BOLT),
                    ME.targets(DENRY),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Graveyard, DENRY, 1),
                    ME.counters(BEARS, CounterKind::PlusOne, 1),
                ]),
        ];
}
