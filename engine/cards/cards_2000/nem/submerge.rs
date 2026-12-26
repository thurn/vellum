// Generated from the card store by `just card header`: notes go below the end marker.
//! Submerge {4}{U}
//! Instant
//!
//! If an opponent controls a Forest and you control an Island, you may cast this spell without
//! paying its mana cost.
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread 4909cb2dd3e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Submerge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::alternative_if(
        &Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        ManaCost::NONE,
        &[],
    )])
    .card();
