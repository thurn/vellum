// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba's Legion {5}{W}{W}
//! Creature — Cat Soldier, 4/6
//!
//! Vigilance
//! This creature can block an additional creature each combat for each Equipment attached to this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KembasLegion
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditionalAmount(
            Objects::This,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::This),
            ]))),
        ),
        when: When::AsUsual,
    })])
    .card();
