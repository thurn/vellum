// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Leonin {4}{W}
//! Creature — Cat Soldier, 4/4
//!
//! {3}{W}: Put a +1/+1 counter on another target attacking creature you control. If that creature
//! is a Cat, it gains first strike until end of turn. (It deals combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::IngeniousLeonin
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Cat),
                ),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
