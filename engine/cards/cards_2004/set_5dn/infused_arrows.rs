// Generated from the card store by `just card header`: notes go below the end marker.
//! Infused Arrows {4}
//! Artifact
//!
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! {T}, Remove X charge counters from this artifact: Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (unread a32481c9cf5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfusedArrows
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_x(CounterKind::Charge),
        ]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
