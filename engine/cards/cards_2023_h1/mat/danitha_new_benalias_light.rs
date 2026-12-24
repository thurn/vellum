// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha, New Benalia's Light {1}{G}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! Vigilance, trample, lifelink
//! Once during each of your turns, you may cast an Aura or Equipment spell from your graveyard.
// End of the generated card header.
// Provisional (unread ac2024407aeb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanithaNewBenaliasLight
    .keywords(
        Keywords::LIFELINK
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::cast_from_graveyard_each_turn(&Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]))])
    .card();
