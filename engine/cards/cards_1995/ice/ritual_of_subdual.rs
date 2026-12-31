// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Subdual {4}{G}{G}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! If a land is tapped for mana, it produces colorless mana instead of any other type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfSubdual
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Types(Types::LAND),
            to: ManaColor::Colorless,
        }),
    ])
    .card();
