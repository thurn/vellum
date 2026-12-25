// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Cohort {1}{R}
//! Creature — Human Warrior Ally, 2/2
//!
//! This creature attacks each combat if able unless you control another Ally.
// End of the generated card header.
// Provisional (unread a67af8bb929b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessCohort
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
