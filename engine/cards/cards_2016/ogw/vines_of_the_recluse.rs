// Generated from the card store by `just card header`: notes go below the end marker.
//! Vines of the Recluse {G}
//! Instant
//!
//! Target creature gets +1/+2 and gains reach until end of turn. Untap it. (A creature with reach
//! can block creatures with flying.)
// End of the generated card header.
// Provisional (unread e4bda8956052, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VinesOfTheRecluse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 2),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
