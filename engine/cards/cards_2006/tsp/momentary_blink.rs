// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentary Blink {1}{W}
//! Instant
//!
//! Exile target creature you control, then return it to the battlefield under its owner's control.
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::MomentaryBlink
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
