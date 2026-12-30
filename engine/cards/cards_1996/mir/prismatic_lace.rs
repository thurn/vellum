// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Lace {U}
//! Instant
//!
//! Target permanent becomes the color or colors of your choice. (This effect lasts indefinitely.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticLace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseColors),
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::Indefinite,
            ),
        ]))])
    .card();
