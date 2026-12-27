// Generated from the card store by `just card header`: notes go below the end marker.
//! Joint Assault {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's paired with a creature, that creature also
//! gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JointAssault
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            Effect::Keyword(&KeywordEffect::PairedWith(target())),
            modify(
                those(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
