// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Wombat {B}{G}
//! Creature — Nightmare Wombat, 2/3
//!
//! {2}{B}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on
//! it.)
//! Permanents you control have "Whenever one or more +1/+1 counters are put on this permanent, put
//! an additional +1/+1 counter on it. This ability triggers only once each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::CursedWombat
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}{G}"))).effect(&Effect::Adapt(2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Whose(&Players::You)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::triggered(
        &Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This).batched(),
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))
    .triggers_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOMBAT: &str = Card::CursedWombat;
    const VAMPIRE: &str = Card::DreamdrinkerVampire;

    // The Vampire uses its once-each-turn ability first. The Wombat's own
    // ability must still be unused afterwards.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cursed Wombat's once-each-turn limit is kept for each permanent")
                .interaction(&[VAMPIRE])
                .battlefield(
                    P0,
                    &[
                        WOMBAT,
                        VAMPIRE,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .actions(&[
                    ME.activates(VAMPIRE, 0),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.counters(VAMPIRE, CounterKind::PlusOne, 2),
                    ME.activates(WOMBAT, 0),
                    Resolve,
                    Resolve,
                    ME.counters(WOMBAT, CounterKind::PlusOne, 3),
                ]),
        ];
}
