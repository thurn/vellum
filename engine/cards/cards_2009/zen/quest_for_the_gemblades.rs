// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Gemblades {1}{G}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a creature, you may put a quest counter
//! on this enchantment.
//! Remove a quest counter from this enchantment and sacrifice it: Put four +1/+1 counters on target
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::QuestForTheGemblades
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove(CounterKind::Quest),
            CostPart::SACRIFICE,
        ]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 4)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
