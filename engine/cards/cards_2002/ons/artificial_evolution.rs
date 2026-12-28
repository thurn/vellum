// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificial Evolution {U}
//! Instant
//!
//! Change the text of target spell or permanent by replacing all instances of one creature type
//! with another. The new creature type can't be Wall. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificialEvolution
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&change_text(
            target(),
            TextWords::CreatureTypesButWall,
            Duration::Indefinite,
        ))])
    .card();
