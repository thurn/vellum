// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spot's Portal {2}{B}
//! Instant
//!
//! Put target creature on the bottom of its owner's library. You lose 2 life unless you control a
//! Villain.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSpotsPortal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Bottom),
            if_then(
                Condition::Not(&Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Villain),
                        Filter::Whose(&Players::You),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
                &lose_life(you(), 2),
            ),
        ]))])
    .card();
