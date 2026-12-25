// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Slumber {3}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Tap up to two target creatures. Put a stun counter on either of them. Then put a stun counter on
//! either of them. (If a permanent with a stun counter would become untapped, remove one from it
//! instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickedSlumber
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            choose(you(), target(), Prompt::new(Purpose::Choose).most(1)),
            add_counters(those(), CounterKind::Stun, 1),
            choose(you(), target(), Prompt::new(Purpose::Choose).most(1)),
            add_counters(those(), CounterKind::Stun, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
