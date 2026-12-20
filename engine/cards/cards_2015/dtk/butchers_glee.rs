// Generated from the card store by `just card header`: notes go below the end marker.
//! Butcher's Glee {2}{B}
//! Instant
//!
//! Target creature gets +3/+0 and gains lifelink until end of turn. Regenerate it. (Damage dealt by
//! a creature with lifelink also causes its controller to gain that much life.)
// End of the generated card header.
// Phase draft 4a63c2ee9e29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ButchersGlee
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
            regenerate(target()),
        ]))])
    .card();
