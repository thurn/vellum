// Generated from the card store by `just card header`: notes go below the end marker.
//! Restrain {2}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt by target attacking creature this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Restrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ),
            draw(you(), 1),
        ]))])
    .card();
