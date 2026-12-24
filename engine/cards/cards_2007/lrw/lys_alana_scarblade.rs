// Generated from the card store by `just card header`: notes go below the end marker.
//! Lys Alana Scarblade {2}{B}
//! Creature — Elf Assassin, 1/1
//!
//! {T}, Discard an Elf card: Target creature gets -X/-X until end of turn, where X is the number of
//! Elves you control.
// End of the generated card header.
// Provisional (unread 5430d2836421, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LysAlanaScarblade
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Subtype(Subtype::Elf)),
    ]))
    .where_x()
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::minus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
