// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchor's Tomb {4}
//! Artifact
//!
//! {2}, {T}: Target permanent you control becomes the color of your choice. (This effect lasts
//! indefinitely.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchorsTomb
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::Indefinite,
            ))],
    )
    .card();
