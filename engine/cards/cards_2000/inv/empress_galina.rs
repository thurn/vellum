// Generated from the card store by `just card header`: notes go below the end marker.
//! Empress Galina {3}{U}{U}
//! Legendary Creature — Merfolk Noble, 1/3
//!
//! {U}{U}, {T}: Gain control of target legendary permanent. (This effect lasts indefinitely.)
// End of the generated card header.
// Phase draft 382ac0ce0270: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmpressGalina
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Supertypes(Supertypes::LEGENDARY),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
