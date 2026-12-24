// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Confrontation {X}{R}
//! Instant
//!
//! Target creature you control gets +X/+0 and gains first strike and trample until end of turn.
// End of the generated card header.
// Provisional (unread 613dbceb19b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FranticConfrontation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::pt_by(&Amount::X, &Amount::Fixed(0), PtSigns::Plus),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
