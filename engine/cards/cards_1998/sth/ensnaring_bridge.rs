// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensnaring Bridge {3}
//! Artifact
//!
//! Creatures with power greater than the number of cards in your hand can't attack.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnsnaringBridge
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::Power,
                Comparison::MoreThan,
                StatValue::Amount(&Amount::Count(&hand_of(&Players::You))),
            ),
        ]))),
        when: When::Never,
    })])
    .card();
