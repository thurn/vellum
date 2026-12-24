// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Contempt {2}{B}{B}
//! Instant
//!
//! Exile target creature or planeswalker. You gain 2 life.
// End of the generated card header.
// Provisional (unread b214face9787, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VraskasContempt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[exile(target()), gain_life(you(), 2)]))])
    .card();
