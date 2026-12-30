// Generated from the card store by `just card header`: notes go below the end marker.
//! Permission Denied {W}{U}
//! Instant
//!
//! Counter target noncreature spell. Your opponents can't cast noncreature spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PermissionDenied
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            counter(target()),
            change_rule(
                &RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
