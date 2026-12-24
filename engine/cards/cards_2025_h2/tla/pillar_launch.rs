// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar Launch {G}
//! Instant
//!
//! Target creature gets +2/+2 and gains reach until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread e86a3110af58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarLaunch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
