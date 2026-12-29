// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavel of the Righteous {2}
//! Artifact — Equipment
//!
//! At the beginning of combat on your turn, put a charge counter on this Equipment.
//! Equipped creature gets +1/+1 for each counter on this Equipment.
//! As long as this Equipment has four or more counters on it, equipped creature has double strike.
//! Equip—Pay {3} or remove a counter from this Equipment.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavelOfTheRighteous
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::AllCounters(&Objects::This),
                &Amount::AllCounters(&Objects::This),
                PtSigns::Plus,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::AllCounters(&Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::equip_for(Cost::of_parts(&[CostPart::OneOf(&[
            Cost::mana(mana("{3}")),
            Cost::of_parts(&[CostPart::remove_any()]),
        ])])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAVEL: &str = Card::GavelOfTheRighteous;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zero counters equips by paying three mana without a choice")
            .battlefield(
                P0,
                &[
                    GAVEL,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.activates(GAVEL, 3),
                Resolve,
                ME.tapped(Card::Plains, 3),
                ME.counters(GAVEL, CounterKind::Charge, 0),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("With counters and mana, choosing mana leaves the counter")
            .permanents(
                P0,
                &[
                    Permanent::new(GAVEL).counters(CounterKind::Charge, 1),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                ],
            )
            .actions(&[
                ME.activates(GAVEL, 3),
                ME.deciding(DecisionKind::Mode, 2),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.tapped(Card::Plains, 3),
                ME.counters(GAVEL, CounterKind::Charge, 1),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        Scenario::new("With counters and mana, choosing remove leaves mana untapped")
            .permanents(
                P0,
                &[
                    Permanent::new(GAVEL).counters(CounterKind::Charge, 1),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                ],
            )
            .actions(&[
                ME.activates(GAVEL, 3),
                ME.deciding(DecisionKind::Mode, 2),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.tapped(Card::Plains, 0),
                ME.counters(GAVEL, CounterKind::Charge, 0),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("With one counter and no mana, equips by removing the counter")
            .permanents(
                P0,
                &[
                    Permanent::new(GAVEL).counters(CounterKind::Charge, 1),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .actions(&[
                ME.activates(GAVEL, 3),
                Resolve,
                ME.counters(GAVEL, CounterKind::Charge, 0),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
