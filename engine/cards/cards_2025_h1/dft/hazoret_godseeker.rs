// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazoret, Godseeker {1}{R}
//! Legendary Creature — God, 5/3
//!
//! Indestructible, haste
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {1}, {T}: Target creature with power 2 or less can't be blocked this turn.
//! Hazoret can't attack or block unless you have max speed.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazoretGodseeker
    .keywords(Keywords::HASTE.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Speed(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))),
    ])
    .card();
