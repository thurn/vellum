// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavabrink Venturer {2}{W}
//! Creature — Human Soldier, 3/3
//!
//! As this creature enters, choose odd or even. (Zero is even.)
//! This creature has protection from each mana value of the chosen quality.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavabrinkVenturer
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Parity)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Chosen(ChosenKind::Parity),
            ))],
        }),
    ])
    .card();
