// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Skyward {U}
//! Instant
//!
//! Target creature gains flying until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread 7a93697f3188, rulings, ui): `just set debt` says what is left to settle.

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
