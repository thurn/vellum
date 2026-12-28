// Generated from the card store by `just card header`: notes go below the end marker.
//! Molecule Man {6}
//! Legendary Creature — Human Villain, 5/5
//!
//! Nonland cards in your hand have miracle {0}. (You may cast a card for its miracle cost when you
//! draw it if it's the first card you drew this turn.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND_IN_HAND: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        yours(),
        Filter::InZone(Zone::Hand),
        nonland(),
    ])),
    condition: None,
    modifications: &[Modification::GrantMiracle(mana("{0}"))],
};

pub static CARD: CardDef = Printed::MoleculeMan
    .abilities(&[Ability::static_ability(&NONLAND_IN_HAND)])
    .card();
