// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Talent {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[−12]: You get an emblem with 'You may activate loyalty abilities of
//! planeswalkers you control on any player's turn any time you could cast an instant.'"
//! Whenever you draw a card, put a loyalty counter on enchanted planeswalker.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::Loyalty,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
