// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Lorebearers {3}{G}
//! Creature — Elf Shaman, 3/3
//!
//! {3}{G}, {T}: Target creature gets +X/+X until end of turn, where X is the number of artifacts
//! your opponents control.
// End of the generated card header.
// Phase draft 45ac92ea7641: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianLorebearers
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
