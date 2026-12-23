// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Pack Squad {2}{W}
//! Creature — Human Mercenary, 2/3
//!
//! At the beginning of combat on your turn, up to one target creature gains first strike and
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildPackSquad
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature().range(0, 1))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
