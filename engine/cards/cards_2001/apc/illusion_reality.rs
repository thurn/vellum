// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusion {U}
//! Instant
//!
//! Target spell or permanent becomes the color of your choice until end of turn.
//!
//! Reality {2}{G}
//! Instant
//!
//! Destroy target artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::IllusionReality,
    PrintedShape::Illusion,
    &[
        Printed::Illusion.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::EndOfTurn,
            ))]),
        Printed::Reality.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target()))]),
    ],
);
