// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Balance {3}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice five lands.
//! Search your library for a land card of each basic land type, put those cards onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasBalance
    .additional_cost(&[CostPart::sacrifice_n(Filter::Types(Types::LAND), 5)])
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::AnyOf(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
            Filter::Subtype(Subtype::Forest),
        ]),
        count: Amount::Fixed(5),
        found: Found::OneOfEach(PutTo::Battlefield { tapped: false }),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
