// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of the Cosmos {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread 00d66b46f2b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfTheCosmos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 3),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
