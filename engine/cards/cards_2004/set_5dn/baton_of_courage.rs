// Generated from the card store by `just card header`: notes go below the end marker.
//! Baton of Courage {3}
//! Artifact
//!
//! Flash
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! Remove a charge counter from this artifact: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 72b66e7be7ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatonOfCourage
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
