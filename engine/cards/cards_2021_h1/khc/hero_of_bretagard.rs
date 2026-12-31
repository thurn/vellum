// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Bretagard {2}{W}
//! Creature — Human Warrior, 1/1
//!
//! Whenever one or more cards are put into exile from your hand or a spell or ability you control
//! exiles one or more permanents from the battlefield, put that many +1/+1 counters on this
//! creature.
//! As long as this creature has five or more counters on it, it has flying and is an Angel in
//! addition to its other types.
//! As long as this creature has ten or more counters on it, it has indestructible and is a God in
//! addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn counters_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::AllCounters(&Objects::This),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}
const FIVE_OR_MORE: Condition = counters_at_least(5);
const TEN_OR_MORE: Condition = counters_at_least(10);

pub static CARD: CardDef = Printed::HeroOfBretagard
    .abilities(&[
        Ability::triggered(&Trigger::exiled_from_hand_or_by_you()).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(FIVE_OR_MORE),
            modifications: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Angel),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(TEN_OR_MORE),
            modifications: &[
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                Modification::AddSubtype(Subtype::God),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("hero of bretagard counts both permanents its controller's spell exiles")
            .interaction(&["Merciless Eviction"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Hero of Bretagard",
                    "Plains",
                    "Plains",
                    "Plains",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                ],
            )
            .hand(P0, &["Merciless Eviction"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Ornithopter", "Ornithopter"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Merciless Eviction"),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Ornithopter"),
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Hero of Bretagard",
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
        Scenario::new("hero of bretagard counts a card exiled from its controller's hand")
            .interaction(&["Psychic Theft", "Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Hero of Bretagard", "Island", "Island"])
            .hand(P0, &["Psychic Theft", "Lightning Bolt"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Psychic Theft"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Hero of Bretagard",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
