// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke Calamity {1}{R}{R}{R}{R}
//! Instant
//!
//! You may cast up to two instant and/or sorcery spells with total mana value 6 or less from your
//! graveyard and/or hand without paying their mana costs. If those spells would be put into your
//! graveyard, exile them instead. Exile Invoke Calamity.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms = CastTerms::FREE
    .spells(&Filter::Types(Types::INSTANT.union(Types::SORCERY)))
    .exiled_instead();

pub static CARD: CardDef = Printed::InvokeCalamity
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_cast_up_to_total(
            you(),
            Objects::CardsIn {
                players: &Players::You,
                zones: &[Zone::Graveyard, Zone::Hand],
            },
            &TERMS,
            2,
            6,
        ),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
