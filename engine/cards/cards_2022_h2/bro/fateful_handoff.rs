// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Handoff {3}{B}
//! Sorcery
//!
//! Draw cards equal to the mana value of target artifact or creature you control. An opponent gains
//! control of that permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatefulHandoff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                yours(),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::ManaValue(target()),
            },
            choose_value(you(), ChosenKind::Opponent),
            modify(
                target(),
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
