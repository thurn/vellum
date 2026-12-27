// Generated from the card store by `just card header`: notes go below the end marker.
//! Hindering Light {W}{U}
//! Instant
//!
//! Counter target spell that targets you or a permanent you control.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinderingLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Whose(&Players::You),
                    },
                ),
                only: false,
            },
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
