// Generated from the card store by `just card header`: notes go below the end marker.
//! Windborne Charge {2}{W}{W}
//! Sorcery
//!
//! Two target creatures you control each get +2/+2 and gain flying until end of turn.
// End of the generated card header.
// Provisional (unread 9cc48a0773b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindborneCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
