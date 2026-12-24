// Generated from the card store by `just card header`: notes go below the end marker.
//! Repurposing Bay {2}{U}
//! Artifact
//!
//! {2}, {T}, Sacrifice another artifact: Search your library for an artifact card with mana value
//! equal to 1 plus the sacrificed artifact's mana value, put that card onto the battlefield, then
//! shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "1 plus the sacrificed artifact's mana value".
const ONE_PLUS_SACRIFICED: Amount =
    Amount::Plus(1, &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)));

pub static CARD: CardDef = Printed::RepurposingBay
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&ONE_PLUS_SACRIFICED),
            ),
        ]),
        Found::ThatCardOntoBattlefield,
    ))
    .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
