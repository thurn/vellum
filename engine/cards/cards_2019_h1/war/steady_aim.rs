// Generated from the card store by `just card header`: notes go below the end marker.
//! Steady Aim {1}{G}
//! Instant
//!
//! Untap target creature. It gets +1/+4 and gains reach until end of turn.
// End of the generated card header.
// Provisional (unread ebc5c50bd665, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadyAim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 4),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
