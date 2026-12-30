// Generated from the card store by `just card header`: notes go below the end marker.
//! Glinting Creeper {4}{G}
//! Creature — Plant, 0/0
//!
//! Converge — This creature enters with two +1/+1 counters on it for each color of mana spent to
//! cast it.
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintingCreeper
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::Paid(PaidAmount::ColorsSpent)),
        )),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CREEPER: &str = Card::GlintingCreeper;
    const CLONE: &str = Card::Clone;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two colors of mana give four counters, and colorless mana none")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .hand(P0, &[CREEPER])
            .actions(&[ME.casts(CREEPER), Resolve, ME.pt(CREEPER, 4, 4)]),
        // The Clone counts the colors spent on it, one here, and not those spent on the Creeper.
        Scenario::new("a Clone of the Creeper counts the colors spent on the Clone")
            .interaction(&[CLONE])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .hand(P0, &[CREEPER])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[CLONE])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(CREEPER),
                Resolve,
                ME.counters(CREEPER, CounterKind::PlusOne, 10),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CLONE),
                Resolve,
                THEM.picks_up_to(CREEPER),
                THEM.pt(CREEPER, 2, 2),
            ]),
    ];
}
