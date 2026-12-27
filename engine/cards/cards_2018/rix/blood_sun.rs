// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Sun {2}{R}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! All lands lose all abilities except mana abilities.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodSun
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::LAND)),
            condition: None,
            modifications: &[Modification::LoseNonManaAbilities],
        }),
    ])
    .card();
