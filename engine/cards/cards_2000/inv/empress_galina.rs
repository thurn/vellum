// Generated from the card store by `just card header`: notes go below the end marker.
//! Empress Galina {3}{U}{U}
//! Legendary Creature — Merfolk Noble, 1/3
//!
//! {U}{U}, {T}: Gain control of target legendary permanent. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 382ac0ce0270, rulings, ui): `just set debt` says what is left to settle.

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
