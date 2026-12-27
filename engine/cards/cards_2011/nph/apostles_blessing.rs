// Generated from the card store by `just card header`: notes go below the end marker.
//! Apostle's Blessing {1}{W/P}
//! Instant
//!
//! ({W/P} can be paid with either {W} or 2 life.)
//! Target artifact or creature you control gains protection from artifacts or from the color of
//! your choice until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApostlesBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            Filter::Whose(&Players::You),
        ])))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(
                Protection::ArtifactOrChosenColor,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
