// Generated from the card store by `just card header`: notes go below the end marker.
//! Sealock Monster {3}{U}{U}
//! Creature — Octopus, 5/5
//!
//! This creature can't attack unless defending player controls an Island.
//! {5}{U}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, target land becomes an Island in addition to its other
//! types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealockMonster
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
        Ability::activated(Cost::mana(mana("{5}{U}{U}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                    Subtype::Island,
                ))],
                Duration::Indefinite,
            )),
    ])
    .card();
