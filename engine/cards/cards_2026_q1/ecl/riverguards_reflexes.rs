// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverguard's Reflexes {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains first strike until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread 79c2217793ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverguardsReflexes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
