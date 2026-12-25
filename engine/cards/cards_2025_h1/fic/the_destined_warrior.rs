// Generated from the card store by `just card header`: notes go below the end marker.
//! The Destined Warrior {1}{W}{U}{B}
//! Legendary Creature — Human Warrior, 3/3
//!
//! First strike, vigilance, menace
//! Cleric, Rogue, Warrior, and Wizard spells you cast cost {1} less to cast.
//! At the beginning of combat on your turn, creatures you control get +1/+0 until end of turn. If
//! you have a full party, creatures you control get +3/+0 until end of turn instead.
// End of the generated card header.
// Provisional (unread 2041465eabfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDestinedWarrior
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::MENACE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Subtype(Subtype::Rogue),
                Filter::Subtype(Subtype::Warrior),
                Filter::Subtype(Subtype::Wizard),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &if_else(
                Condition::Compare(
                    Amount::Party(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(3, 0)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ),
    ])
    .card();
