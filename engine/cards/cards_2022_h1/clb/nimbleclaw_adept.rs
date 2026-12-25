// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbleclaw Adept {3}{U}
//! Creature — Dragon Wizard, 2/3
//!
//! Bigby's Hand — {T}: Untap two other target permanents. Activate only as a sorcery and only once
//! each turn.
// End of the generated card header.
// Provisional (unread b2abd394abbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleclawAdept
    .abilities(&[Ability::activated(Cost::TAP)
        .once_each_turn()
        .as_a_sorcery()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Bigby's Hand")])
    .card();
