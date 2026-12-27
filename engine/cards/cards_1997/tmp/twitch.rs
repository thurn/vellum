// Generated from the card store by `just card header`: notes go below the end marker.
//! Twitch {2}{U}
//! Instant
//!
//! You may tap or untap target artifact, creature, or land.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Twitch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ])))
        .effect(&sequence(&[
            may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ),
            draw(you(), 1),
        ]))])
    .card();
