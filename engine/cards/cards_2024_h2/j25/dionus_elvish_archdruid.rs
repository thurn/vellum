// Generated from the card store by `just card header`: notes go below the end marker.
//! Dionus, Elvish Archdruid {3}{G}
//! Legendary Creature — Elf Druid, 3/3
//!
//! Elves you control have "Whenever this creature becomes tapped during your turn, untap it and put
//! a +1/+1 counter on it. This ability triggers only once each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DionusElvishArchdruid
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Elf), yours()])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .triggers_while(&Condition::TurnOf(Players::You))
        .triggers_once_each_turn()
        .effect(&sequence(&[
            Effect::Untap(this()),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
