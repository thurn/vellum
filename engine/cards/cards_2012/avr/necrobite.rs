// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrobite {2}{B}
//! Instant
//!
//! Target creature gains deathtouch until end of turn. Regenerate it. (The next time that creature
//! would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 694968f67bc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrobite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            regenerate(target()),
        ]))])
    .card();
