// Generated from the card store by `just card header`: notes go below the end marker.
//! Dargo, the Shipwrecker {6}{R}
//! Legendary Creature — Giant Pirate, 7/5
//!
//! As an additional cost to cast this spell, you may sacrifice any number of artifacts and/or
//! creatures. This spell costs {2} less to cast for each permanent sacrificed this way and {2} less
//! to cast for each other artifact or creature you've sacrificed this turn.
//! Trample
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

/// The permanents sacrificed to cast Dargo are sacrificed after its total cost is determined, so
/// each of them is counted once, by the casting option.
const SACRIFICED_EARLIER: Amount = Amount::Times(
    2,
    &Amount::Tally(
        Players::You,
        Tally::SacrificedMatching(&ARTIFACT_OR_CREATURE),
        Span::ThisTurn,
    ),
);

pub static CARD: CardDef = Printed::DargoTheShipwrecker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&SACRIFICED_EARLIER)).on_the_stack(),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .casting(&[CastingOption::ReducingSacrifice {
        filter: ARTIFACT_OR_CREATURE,
        less: 2,
    }])
    .card();
