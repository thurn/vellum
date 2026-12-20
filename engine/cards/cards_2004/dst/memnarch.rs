// Generated from the card store by `just card header`: notes go below the end marker.
//! Memnarch {7}
//! Legendary Artifact Creature — Wizard, 4/5
//!
//! {1}{U}{U}: Target permanent becomes an artifact in addition to its other types. (This effect
//! lasts indefinitely.)
//! {3}{U}: Gain control of target artifact. (This effect lasts indefinitely.)
// End of the generated card header.
// Phase draft ee8d22d0ebf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Memnarch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{U}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::AddTypes(Types::ARTIFACT)],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
