// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Boneslasher {2}{B}
//! Creature — Zombie Minotaur, 3/3
//!
//! This creature can't block unless you control another Zombie.
// End of the generated card header.
// Provisional (unread c40b973e2ade, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingBoneslasher
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
