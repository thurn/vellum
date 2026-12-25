// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxin Analysis {B}
//! Instant
//!
//! Target creature gains deathtouch and lifelink until end of turn. Investigate. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ToxinAnalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            ),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
