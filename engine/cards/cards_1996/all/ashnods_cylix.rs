// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Cylix {2}
//! Artifact
//!
//! {3}, {T}: Target player looks at the top three cards of their library, puts one of them back on
//! top of their library, then exiles the rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshnodsCylix
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&Effect::Dig {
                player: target_player(),
                library: None,
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 1,
                top_optional: false,
                rest: LibraryRest::Exile,
            })],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
