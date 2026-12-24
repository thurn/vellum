// Generated from the card store by `just card header`: notes go below the end marker.
//! Keep Safe {1}{U}
//! Instant
//!
//! Counter target spell that targets a permanent you control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d29fe4651406, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeepSafe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                }),
                only: false,
            },
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
