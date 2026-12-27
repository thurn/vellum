// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Branchbender {2}{G}
//! Creature — Elf Druid, 2/2
//!
//! {T}: Until end of turn, target Forest becomes an X/X Treefolk creature in addition to its other
//! types, where X is the number of Elves you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishBranchbender
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Forest),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Treefolk),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
