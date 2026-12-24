// Generated from the card store by `just card header`: notes go below the end marker.
//! Felhide Brawler {1}{B}
//! Creature — Minotaur, 2/2
//!
//! This creature can't block unless you control another Minotaur.
// End of the generated card header.
// Provisional (unread 3d65a50c54dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelhideBrawler
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Minotaur),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
