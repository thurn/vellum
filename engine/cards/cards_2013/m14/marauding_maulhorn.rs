// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Maulhorn {2}{R}{R}
//! Creature — Beast, 5/3
//!
//! This creature attacks each combat if able unless you control a creature named Advocate of the
//! Beast.
// End of the generated card header.
// Provisional (unread 5b36716b1784, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingMaulhorn
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Named("Advocate of the Beast"),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
