// Generated from the card store by `just card header`: notes go below the end marker.
//! Timberwatch Elf {2}{G}
//! Creature — Elf, 1/2
//!
//! {T}: Target creature gets +X/+X until end of turn, where X is the number of Elves on the
//! battlefield.
// End of the generated card header.
// Provisional (unread 4e98c817dccf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberwatchElf
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
