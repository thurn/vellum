// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Skyward {U}
//! Instant
//!
//! Target creature gains flying until end of turn. Untap it.
// End of the generated card header.
// Phase draft 7a93697f3188: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultSkyward
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
