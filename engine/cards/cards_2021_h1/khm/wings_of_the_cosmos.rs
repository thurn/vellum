// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of the Cosmos {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Untap it.
// End of the generated card header.
// Phase draft 00d66b46f2b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
