// Generated from the card store by `just card header`: notes go below the end marker.
//! Kukemssa Serpent {3}{U}
//! Creature — Serpent, 4/3
//!
//! This creature can't attack unless defending player controls an Island.
//! {U}, Sacrifice an Island: Target land an opponent controls becomes an Island until end of turn.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 7e7c3931a0cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KukemssaSerpent
    .abilities(&[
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
        Ability::activated(Cost::of(
            mana("{U}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Island))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
            Duration::EndOfTurn,
        )),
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
    .card();
