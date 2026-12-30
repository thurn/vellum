// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Might {1}{G}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn. That creature gets an additional +4/+4 until end
//! of turn unless any player pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            unless_any(
                &modify(
                    target(),
                    &[Modification::ModifyPt(4, 4)],
                    Duration::EndOfTurn,
                ),
                each_player(),
                Cost::mana(mana("{2}")),
            ),
        ]))])
    .card();
