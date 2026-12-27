// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack's Disdain {1}{B}
//! Instant
//!
//! Choose a creature type. Target creature gets -1/-1 until end of turn for each permanent of the
//! chosen type you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PacksDisdain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Chosen(ChosenKind::CreatureType),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Chosen(ChosenKind::CreatureType),
                    ]))),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
