// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone, Infinite Analyst {1}{G}{U}
//! Legendary Creature — Human Wizard, 0/4
//!
//! The first spell you cast with {X} in its mana cost each turn costs {1} less to cast for each
//! +1/+1 counter on Zimone.
//! Whenever you cast your first spell with {X} in its mana cost each turn, put two +1/+1 counters
//! on Zimone.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZimoneInfiniteAnalyst
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::ManaCostHasX,
            SpellCost::LessBy(&Amount::Counters(Objects::This, CounterKind::PlusOne)),
        )),
        Ability::triggered(
            &const {
                Trigger::casts(Players::You, Filter::ManaCostHasX)
                    .numbered(CastNumber::ByCasterMatching(1))
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::Name)]),
        Wording::of(1).refers(&[(0, Reference::It), (1, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
