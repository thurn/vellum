// Generated from the card store by `just card header`: notes go below the end marker.
//! Marjhan {5}{U}{U}
//! Creature — Serpent, 8/8
//!
//! This creature doesn't untap during your untap step.
//! {U}{U}, Sacrifice a creature: Untap this creature. Activate only during your upkeep.
//! This creature can't attack unless defending player controls an Island.
//! {U}{U}: This creature gets -1/-0 until end of turn and deals 1 damage to target attacking
//! creature without flying.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 610a85b2ebd7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Marjhan
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{U}{U}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .effect(&Effect::Untap(this())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::mana(mana("{U}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                ),
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            ])),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(3).joined(&[Join::And])])
    .card();
