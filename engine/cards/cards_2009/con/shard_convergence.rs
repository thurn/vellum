// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard Convergence {3}{G}
//! Sorcery
//!
//! Search your library for a Plains card, an Island card, a Swamp card, and a Mountain card. Reveal
//! those cards, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardConvergence
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::AnyOf(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
        ]),
        count: Amount::Fixed(4),
        found: Found::OneOfEach(PutTo::Hand { reveal: true }),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
