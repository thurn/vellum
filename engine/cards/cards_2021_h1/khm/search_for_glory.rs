// Generated from the card store by `just card header`: notes go below the end marker.
//! Search for Glory {2}{W}
//! Snow Sorcery
//!
//! Search your library for a snow permanent card, a legendary card, or a Saga card, reveal it, put
//! it into your hand, then shuffle. You gain 1 life for each {S} spent to cast this spell. ({S} is
//! mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearchForGlory
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Supertypes(Supertypes::SNOW),
                    Filter::Types(Types::PERMANENT),
                ]),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Subtype(Subtype::Saga),
            ]),
            Found::RevealToHand,
        ),
        Effect::GainLife {
            player: you(),
            amount: Amount::Paid(PaidAmount::SnowManaSpent),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
