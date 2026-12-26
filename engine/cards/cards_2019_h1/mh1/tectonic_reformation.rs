// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Reformation {1}{R}
//! Enchantment
//!
//! Each land card in your hand has cycling {R}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each land card in your hand".
const YOUR_LAND_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    yours(),
    Filter::InZone(Zone::Hand),
]);

pub static CARD: CardDef = Printed::TectonicReformation
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_LAND_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .grants(&[Ability::cycling(mana("{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
