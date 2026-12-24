// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Play {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains reach until end of turn. Put a +1/+1 counter on it. (A
//! creature with reach can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 40b74cbb5e94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BigPlay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::PlusOne, 1),
        ]))])
    .card();
