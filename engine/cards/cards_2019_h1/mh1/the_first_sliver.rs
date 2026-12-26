// Generated from the card store by `just card header`: notes go below the end marker.
//! The First Sliver {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 7/7
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Sliver spells you cast have cascade.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Sliver spells you cast".
const YOUR_SLIVER_SPELLS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Sliver),
    yours(),
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::TheFirstSliver
    .abilities(&[
        Ability::cascade(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_SLIVER_SPELLS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
    ])
    .grants(&[Ability::cascade()])
    .card();
