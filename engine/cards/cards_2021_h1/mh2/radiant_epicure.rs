// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Epicure {4}{B}
//! Creature — Vampire Wizard, 5/5
//!
//! Converge — When this creature enters, each opponent loses X life and you gain X life, where X is
//! the number of colors of mana spent to cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantEpicure
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Paid(PaidAmount::ColorsSpent),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Paid(PaidAmount::ColorsSpent),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EPICURE: &str = Card::RadiantEpicure;
    const MURDER: &str = Card::Murder;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("three colors of mana drain each opponent for 3")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                    Card::Wastes,
                ],
            )
            .hand(P0, &[EPICURE])
            .actions(&[
                ME.casts(EPICURE),
                Resolve,
                Resolve,
                ME.life(23),
                THEM.life(17),
            ]),
        // What was spent never changes, so an Epicure that has left still counts it.
        Scenario::new("the drain counts the colors after the Epicure has died")
            .interaction(&[MURDER])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[EPICURE])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[MURDER])
            .actions(&[
                ME.casts(EPICURE),
                Resolve,
                ME.passes(),
                THEM.casts(MURDER),
                Resolve,
                ME.has(Zone::Graveyard, EPICURE, 1),
                ME.life(22),
                THEM.life(18),
            ]),
    ];
}
