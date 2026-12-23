// Generated from the card store by `just card header`: notes go below the end marker.
//! Ersatz Gnomes {3}
//! Artifact Creature — Gnome, 1/1
//!
//! {T}: Target spell becomes colorless.
//! {T}: Target permanent becomes colorless until end of turn.
// End of the generated card header.
// Phase draft 372ee86144be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErsatzGnomes
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::spell())
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::NONE)],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::NONE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
