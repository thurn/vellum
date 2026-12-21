// Generated from the card store by `just card header`: notes go below the end marker.
//! Whalebone Glider {2}
//! Artifact
//!
//! {2}, {T}: Target creature with power 3 or less gains flying until end of turn.
// End of the generated card header.
// Phase draft 5e9db73ddf1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhaleboneGlider
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
