// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindspring Merfolk {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Exhaust — {X}{U}{U}, {T}: Draw X cards. Put a +1/+1 counter on each Merfolk creature you
//! control. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindspringMerfolk
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{U}{U}"), &[CostPart::TAP]))
            .exhaust()
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::X,
                },
                add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
