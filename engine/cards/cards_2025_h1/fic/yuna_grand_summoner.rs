// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuna, Grand Summoner {1}{G}{W}{U}
//! Legendary Creature — Human Cleric, 1/5
//!
//! Grand Summon — {T}: Add one mana of any color. When you next cast a creature spell this turn,
//! that creature enters with two additional +1/+1 counters on it.
//! Whenever another permanent you control is put into a graveyard from the battlefield, if it had
//! one or more counters on it, you may put that number of +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Every counter the permanent had as it left, whatever its kind.
const COUNTERS: Amount = Amount::AllCounters(&Objects::TriggeredOn);

pub static CARD: CardDef = Printed::YunaGrandSummoner
    .abilities(&[
        Ability::mana_then(
            Cost::part(&CostPart::TAP),
            &sequence(&[add_mana(you(), ManaSet::any_color(1)), delay(2)]),
        ),
        Ability::triggered(
            &const {
                // `Dies` keeps the permanent as it last existed, with its counters.
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(yours()),
                )
            },
        )
        .only_if(&Condition::Compare(
            COUNTERS,
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: COUNTERS,
            },
        )),
        Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn()).effect(
            &enters_with_additional(Objects::TriggeredOn, CounterKind::PlusOne, Amount::Fixed(2)),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Grand Summon")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YUNA: &str = Card::YunaGrandSummoner;
    const PRISM: &str = Card::PentadPrism;
    const DISENCHANT: &str = Card::Disenchant;

    const DISENCHANTS: Scenario = Scenario::setup()
        .interaction(&[PRISM, DISENCHANT])
        .hand(P1, &[DISENCHANT])
        .battlefield(P1, &[Card::Plains, Card::Plains])
        .at(2, P1, TurnStep::PrecombatMain);

    pub const SCENARIOS: &[Scenario] = &[
        // Pentad Prism is no creature, and its counters are charge counters.
        DISENCHANTS
            .titled("Yuna counts counters of any kind on a permanent of any type")
            .permanents(
                P0,
                &[
                    Permanent::new(YUNA),
                    Permanent::new(PRISM).counters(CounterKind::Charge, 3),
                ],
            )
            .actions(&[
                THEM.casts(DISENCHANT),
                Resolve,
                Resolve,
                ME.yes(),
                ME.counters(YUNA, CounterKind::PlusOne, 3),
            ]),
        DISENCHANTS
            .titled("Yuna does not trigger for a permanent with no counters")
            .battlefield(P0, &[YUNA, PRISM])
            .actions(&[
                THEM.casts(DISENCHANT),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, PRISM, 1),
            ]),
    ];
}
