// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Curdle {3}{B}
//! Instant
//!
//! Destroy target creature. Put a menace counter on a creature you control. (It can't be blocked
//! except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodCurdle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::Menace, 1),
            ]),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
