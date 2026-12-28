// Generated from the card store by `just card header`: notes go below the end marker.
//! Bast, Panther Goddess {2}{G}{W}
//! Legendary Creature — Cat God, 4/4
//!
//! Reach, trample, indestructible
//! Bast can't attack or block unless you control three or more creatures.
//! Whenever you attack, target attacking creature gets +X/+X until end of turn, where X is the
//! number of creatures you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::BastPantherGoddess
    .keywords(
        Keywords::INDESTRUCTIBLE
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            CREATURES_YOU_CONTROL,
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))),
        Ability::triggered(&Trigger::attack(Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &CREATURES_YOU_CONTROL,
                    &CREATURES_YOU_CONTROL,
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
