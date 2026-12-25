// Generated from the card store by `just card header`: notes go below the end marker.
//! Killer's Mask {2}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, manifest dread, then attach this Equipment to that creature. (Look
//! at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature
//! and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature
//! card.)
//! Equipped creature has menace.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillersMask
    .abilities(&[
        when_enters(&sequence(&[manifest_dread(you()), attach(this(), those())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
