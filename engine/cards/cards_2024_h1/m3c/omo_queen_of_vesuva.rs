// Generated from the card store by `just card header`: notes go below the end marker.
//! Omo, Queen of Vesuva {2}{G/U}
//! Legendary Creature — Shapeshifter Noble, 1/5
//!
//! Whenever Omo enters or attacks, put an everything counter on each of up to one target land and
//! up to one target creature.
//! Each land with an everything counter on it is every land type in addition to its other types.
//! Each nonland creature with an everything counter on it is every creature type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// One land that is also a creature may be both targets, and then gets two counters.
static MARKS: Effect = add_counters_to_both(target(), nth_target(1), CounterKind::Everything, 1);

const TARGETS: [TargetSpec; 2] = [
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::LAND)),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
];

pub static CARD: CardDef = Printed::OmoQueenOfVesuva
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&TARGETS)
            .effect(&MARKS),
        Ability::triggered(&Trigger::ATTACKS)
            .targeting(&TARGETS)
            .effect(&MARKS)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                with_counter(CounterKind::Everything),
            ])),
            condition: None,
            modifications: &[Modification::AddEveryLandType],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::LAND)),
                with_counter(CounterKind::Everything),
            ])),
            condition: None,
            modifications: &[Modification::AddEveryCreatureType],
        }),
    ])
    .wordings(&[
        Wording::of(0).says_each(),
        Wording::of(1).says_each(),
        Wording::of(2).says_each(),
        Wording::of(3).says_each(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Imperious Perfect pumps a creature Omo made every creature type")
                .interaction(&[Card::CoilingWoodworm, Card::ImperiousPerfect])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::CoilingWoodworm,
                        Card::ImperiousPerfect,
                    ],
                )
                .hand(P0, &[Card::OmoQueenOfVesuva])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::OmoQueenOfVesuva),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::choose(P0, DecisionKind::Target, Card::CoilingWoodworm),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::CoilingWoodworm,
                        kind: CounterKind::Everything,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::CoilingWoodworm,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ];
}
