// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Brawlers {1}{R}
//! Creature — Human Soldier, 4/4
//!
//! This creature can't attack if defending player controls an untapped land.
//! This creature can't block if you control an untapped land.
// End of the generated card header.
// Provisional (unread b2ab2db1e89b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranBrawlers
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Tapped),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
