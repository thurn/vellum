// Generated from the card store by `just card header`: notes go below the end marker.
//! Alter Reality {1}{U}
//! Instant
//!
//! Change the text of target spell or permanent by replacing all instances of one color word with
//! another. (This effect lasts indefinitely.)
//! Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlterReality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&change_text(
            target(),
            TextWords::Colors,
            Duration::Indefinite,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[],
    }])
    .card();
