// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvergill Douser {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Target creature gets -X/-0 until end of turn, where X is the number of Merfolk and/or
//! Faeries you control.
// End of the generated card header.
// Provisional (unread 50d72c689988, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergillDouser
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Faerie),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
                &Amount::Fixed(0),
                PtSigns::MinusPlus,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
