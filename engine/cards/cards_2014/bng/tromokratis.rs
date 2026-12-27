// Generated from the card store by `just card header`: notes go below the end marker.
//! Tromokratis {5}{U}{U}
//! Legendary Creature — Kraken, 8/8
//!
//! Tromokratis has hexproof unless it's attacking or blocking.
//! Tromokratis can't be blocked unless all creatures defending player controls block it. (If any
//! creature that player controls doesn't block this creature, it can't be blocked.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tromokratis
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::This,
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AllDefendingCreatures)),
    ])
    .card();
