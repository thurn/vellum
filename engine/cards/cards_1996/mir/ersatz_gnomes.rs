// Generated from the card store by `just card header`: notes go below the end marker.
//! Ersatz Gnomes {3}
//! Artifact Creature — Gnome, 1/1
//!
//! {T}: Target spell becomes colorless.
//! {T}: Target permanent becomes colorless until end of turn.
// End of the generated card header.
// Provisional (unread 372ee86144be, rulings, ui): `just set debt` says what is left to settle.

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
