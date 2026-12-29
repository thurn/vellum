// Generated from the card store by `just card header`: notes go below the end marker.
//! Delightful Discovery {4}{U}
//! Instant
//!
//! This spell costs {1} less to cast for each spell your opponents have cast this turn.
//! Scry 2, then draw two cards. (To scry 2, look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelightfulDiscovery
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::EachOpponent,
            Tally::SpellsCast,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 2)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
