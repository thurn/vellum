// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally Maneuver {2}{W}
//! Instant
//!
//! Target creature gets +2/+0 and gains first strike until end of turn. Up to one other target
//! creature gets +0/+2 and gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 11230d669167, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyManeuver
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[
                    Modification::ModifyPt(0, 2),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
