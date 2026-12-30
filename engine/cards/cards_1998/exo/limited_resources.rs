// Generated from the card store by `just card header`: notes go below the end marker.
//! Limited Resources {W}
//! Enchantment
//!
//! When this enchantment enters, each player chooses five lands they control and sacrifices the
//! rest.
//! Players can't play lands as long as ten or more lands are on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Ten or more lands are on the battlefield."
const TEN_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::Types(Types::LAND))),
    Comparison::AtLeast,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::LimitedResources
    .abilities(&[
        when_enters(&keep_and_sacrifice_rest(
            Players::EachPlayer,
            Filter::Types(Types::LAND),
            5,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayLands,
            when: When::Never,
        })
        .only_if(&TEN_LANDS),
    ])
    .card();
