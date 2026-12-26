// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhonas the Indomitable {2}{G}
//! Legendary Creature — God, 5/5
//!
//! Deathtouch, indestructible
//! Rhonas can't attack or block unless you control another creature with power 4 or greater.
//! {2}{G}: Another target creature gets +2/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RhonasTheIndomitable
    .keywords(Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_least(4),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
