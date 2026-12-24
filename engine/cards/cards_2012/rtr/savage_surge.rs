// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Surge {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Untap that creature.
// End of the generated card header.
// Provisional (unread ef420a11406f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
