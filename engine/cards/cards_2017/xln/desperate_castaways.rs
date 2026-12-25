// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Castaways {1}{B}
//! Creature — Human Pirate, 2/3
//!
//! This creature can't attack unless you control an artifact.
// End of the generated card header.
// Provisional (unread b70e0fc64c2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateCastaways
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
