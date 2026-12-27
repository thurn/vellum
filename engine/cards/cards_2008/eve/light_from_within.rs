// Generated from the card store by `just card header`: notes go below the end marker.
//! Light from Within {2}{W}{W}
//! Enchantment
//!
//! Chroma — Each creature you control gets +1/+1 for each white mana symbol in its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each white mana symbol in its mana cost", of each creature affected.
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: Objects::Those,
    colors: Colors::WHITE,
};

pub static CARD: CardDef = Printed::LightFromWithin
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::plus_pt_by(&SYMBOLS, &SYMBOLS)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
