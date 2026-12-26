// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Over Matter {2}{U}{U}{U}{U}
//! Enchantment
//!
//! Discard a card: You may tap or untap target artifact, creature, or land.
// End of the generated card header.
// Provisional (unread 50fe6ebd4500, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindOverMatter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
    ])
    .card();
