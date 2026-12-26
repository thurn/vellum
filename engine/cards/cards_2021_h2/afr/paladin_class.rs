// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin Class {W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Spells your opponents cast during your turn cost {1} more to cast.
//! {2}{W}: Level 2
//! Creatures you control get +1/+1.
//! {4}{W}: Level 3
//! Whenever you attack, until end of turn, target attacking creature gets +1/+1 for each other
//! attacking creature and gains double strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]);

/// The target is one of the attacking creatures, so the others are one fewer.
const OTHER_ATTACKERS: Amount = Amount::Difference(
    &Amount::Count(&permanents(ATTACKING)),
    &Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::PaladinClass
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::More(1),
        ))
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::level(2, Cost::mana(mana("{2}{W}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{4}{W}"))),
        Ability::triggered(&Trigger::attack(Players::You))
            .at_class_level(3)
            .target(&TargetSpec::one(TargetKind::Permanent, ATTACKING))
            .effect(&modify(
                target(),
                &[
                    Modification::pt_by(&OTHER_ATTACKERS, &OTHER_ATTACKERS, PtSigns::Plus),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
