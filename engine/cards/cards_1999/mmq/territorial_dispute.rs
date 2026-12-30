// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Dispute {4}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a land.
//! Players can't play lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialDispute
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayLands,
            when: When::Never,
        }),
    ])
    .card();
