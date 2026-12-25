// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Channeler {3}{G}
//! Creature — Elf Druid, 3/3
//!
//! At the beginning of combat on your turn, target Elf you control gains trample and gets +X/+X
//! until end of turn, where X is the number of Forests you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirkwoodChanneler
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Forest),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Forest),
                            Filter::Whose(&Players::You),
                        ]))),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
