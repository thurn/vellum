// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Sages {3}{U}
//! Artifact Creature — Vedalken Wizard, 2/3
//!
//! {2}{U}: Untap target artifact.
// End of the generated card header.
// Provisional (unread de9f99fa1da5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeSages
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
