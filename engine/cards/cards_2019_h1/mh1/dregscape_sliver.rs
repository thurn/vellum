// Generated from the card store by `just card header`: notes go below the end marker.
//! Dregscape Sliver {1}{B}
//! Creature — Sliver, 2/2
//!
//! Each Sliver creature card in your graveyard has unearth {2}.
//! Unearth {2} ({2}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Sliver creature card in your graveyard".
const YOUR_SLIVER_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Sliver),
    yours(),
    Filter::InZone(Zone::Graveyard),
]);

pub static CARD: CardDef = Printed::DregscapeSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_SLIVER_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::unearth(mana("{2}"), 2),
        Ability::unearth_exile(),
    ])
    .grants(&[Ability::unearth(mana("{2}"), 2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
