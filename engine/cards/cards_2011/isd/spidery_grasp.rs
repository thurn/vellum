// Generated from the card store by `just card header`: notes go below the end marker.
//! Spidery Grasp {2}{G}
//! Instant
//!
//! Untap target creature. It gets +2/+4 and gains reach until end of turn. (It can block creatures
//! with flying.)
// End of the generated card header.
// Phase draft 0b661798dd62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpideryGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 4),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
