// Generated from the card store by `just card header`: notes go below the end marker.
//! Hyperion Blacksmith {1}{R}{R}
//! Creature — Human Artificer, 2/2
//!
//! {T}: You may tap or untap target artifact an opponent controls.
// End of the generated card header.
// Provisional (unread cd6d6cfc81b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyperionBlacksmith
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .card();
