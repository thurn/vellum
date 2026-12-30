// Generated from the card store by `just card header`: notes go below the end marker.
//! T-45 Power Armor {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, you get {E}{E} (two energy counters).
//! Equipped creature gets +3/+3 and doesn't untap during its controller's untap step.
//! At the beginning of your upkeep, you may pay {E}. If you do, untap equipped creature, then put
//! your choice of a menace, trample, or lifelink counter on it.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::T45PowerArmor
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 1)],
                ),
            ),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::Untap(Objects::AttachedTo),
                    add_counter_of_choice(
                        Objects::AttachedTo,
                        &[
                            CounterKind::Menace,
                            CounterKind::Trample,
                            CounterKind::Lifelink,
                        ],
                    ),
                ]),
            ),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(3)
            .joined(&[Join::Stop, Join::Then])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
