// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitnap {2}{U}{U}
//! Enchantment — Aura
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, when it
//! enters, they draw a card.)
//! Enchant creature
//! When this Aura enters, tap enchanted creature. If the gift wasn't promised, put three stun
//! counters on it.
//! You control enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::Kitnap
    .abilities(&[
        Ability::gift_enters(&GIFT_A_CARD),
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            if_then(
                Condition::Not(&Condition::Paid(CastingKind::Gift)),
                &add_counters(Objects::AttachedTo, CounterKind::Stun, 3),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .casting(&[CastingOption::Gift])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
