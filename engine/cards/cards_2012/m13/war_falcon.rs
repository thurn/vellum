// Generated from the card store by `just card header`: notes go below the end marker.
//! War Falcon {W}
//! Creature — Bird, 2/1
//!
//! Flying
//! This creature can't attack unless you control a Knight or a Soldier.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Knight),
                    Filter::Subtype(Subtype::Soldier),
                ]),
                Filter::Whose(&Players::You),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
