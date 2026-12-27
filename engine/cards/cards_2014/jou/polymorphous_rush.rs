// Generated from the card store by `just card header`: notes go below the end marker.
//! Polymorphous Rush {2}{U}
//! Instant
//!
//! Strive — This spell costs {1}{U} more to cast for each target beyond the first.
//! Choose a creature on the battlefield. Any number of target creatures you control each become a
//! copy of that creature until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolymorphousRush
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{U}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents(creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                become_copy(target(), Objects::Those, Duration::EndOfTurn),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
