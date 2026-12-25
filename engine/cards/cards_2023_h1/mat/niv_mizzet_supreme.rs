// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Supreme {W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 5/5
//!
//! Flying, hexproof from monocolored
//! Each instant and sorcery card in your graveyard that's exactly two colors has jump-start. (You
//! may cast that card from your graveyard by discarding a card in addition to paying its other
//! costs. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetSupreme
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_MONOCOLORED))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            instant_or_sorcery(),
            Filter::InZone(Zone::Graveyard),
            yours(),
            two_colors(),
        ])),
        modifications: &[Modification::GrantJumpStart],
        condition: None,
    })])
    .card();
