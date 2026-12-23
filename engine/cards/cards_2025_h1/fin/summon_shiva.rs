// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Shiva {3}{U}{U}
//! Enchantment Creature — Saga Elemental, 4/5
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Heavenly Strike — Tap target creature an opponent controls. Put a stun counter on it.
//! (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! III — Diamond Dust — Draw a card for each tapped creature your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Tapped creature your opponents control."
const TAPPED_OPPOSING_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Tapped,
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::SummonShiva
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::chapter(3).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&TAPPED_OPPOSING_CREATURES),
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Heavenly Strike"),
        FlavorWord::new(1, "Diamond Dust"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
