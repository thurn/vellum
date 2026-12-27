// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinflame {1}{R}
//! Sorcery
//!
//! Strive — This spell costs {2}{R} more to cast for each target beyond the first.
//! Choose any number of target creatures you control. For each of them, create a token that's a
//! copy of that creature, except it has haste. Exile those tokens at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Twinflame
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{R}")),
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
                for_each_object(
                    target(),
                    &create_copy_except(you(), Objects::Each, ExceptIx::new(0)),
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
