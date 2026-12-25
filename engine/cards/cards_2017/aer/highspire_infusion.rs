// Generated from the card store by `just card header`: notes go below the end marker.
//! Highspire Infusion {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn. You get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread 40887fb55e4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighspireInfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            add_player_counters(you(), CounterKind::Energy, 2),
        ]))])
    .card();
