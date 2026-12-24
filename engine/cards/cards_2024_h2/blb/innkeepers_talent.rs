// Generated from the card store by `just card header`: notes go below the end marker.
//! Innkeeper's Talent {1}{G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
//! {G}: Level 2
//! Permanents you control with counters on them have ward {1}.
//! {3}{G}: Level 3
//! If you would put one or more counters on a permanent or player, put twice that many of each of
//! those kinds of counters on that permanent or player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DOUBLED: Replacement =
    Replacement::counters_you_put(&Filter::Any, Players::EachPlayer, Rewrite::Multiply(2));

pub static CARD: CardDef = Printed::InnkeepersTalent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(2, Cost::mana(mana("{G}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[yours(), with_any_counter()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{3}{G}"))),
        Ability::replacing(&DOUBLED).at_class_level(3),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
