// Generated from the card store by `just card header`: notes go below the end marker.
//! Clever Concealment {2}{W}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Any number of target nonland permanents you control phase out. (Treat them and anything attached
//! to them as though they don't exist until your next turn.)
// End of the generated card header.
// Provisional (unread b9bdfab46464, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleverConcealment
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&phase_out(target()))])
    .card();
