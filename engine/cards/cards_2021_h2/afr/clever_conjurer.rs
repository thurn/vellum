// Generated from the card store by `just card header`: notes go below the end marker.
//! Clever Conjurer {2}{U}
//! Creature — Gnome Wizard, 2/3
//!
//! Mage Hand — {T}: Untap target permanent not named Clever Conjurer. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 8965655522d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleverConjurer
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Named("Clever Conjurer")),
        ))
        .effect(&Effect::Untap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Mage Hand")])
    .card();
