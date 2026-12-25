// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Windbreaker {2}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, manifest dread, then attach this Equipment to that creature. (Look
//! at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature
//! and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature
//! card.)
//! Equipped creature has flying.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedWindbreaker
    .abilities(&[
        when_enters(&sequence(&[manifest_dread(you()), attach(this(), those())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
