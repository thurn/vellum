// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash Landing {2}{G}
//! Instant
//!
//! Target creature with flying loses flying until end of turn. Crash Landing deals damage to that
//! creature equal to the number of Forests you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FORESTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Forest),
    yours(),
])));

pub static CARD: CardDef = Printed::CrashLanding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Keywords(Keywords::FLYING),
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: FORESTS,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
