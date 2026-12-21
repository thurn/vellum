// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Spike {2}{R}{R}
//! Sorcery
//!
//! Destroy target land. Add {R}{R}.
// End of the generated card header.
// Phase draft f7de8e5a0204: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
        ]))])
    .card();
