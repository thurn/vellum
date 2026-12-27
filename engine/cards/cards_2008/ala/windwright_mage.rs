// Generated from the card store by `just card header`: notes go below the end marker.
//! Windwright Mage {W}{U}{B}
//! Artifact Creature — Human Wizard, 2/2
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! This creature has flying as long as an artifact card is in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact card is in your graveyard".
static ARTIFACT_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::ARTIFACT),
);

pub static CARD: CardDef = Printed::WindwrightMage
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&ARTIFACT_CARDS)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
