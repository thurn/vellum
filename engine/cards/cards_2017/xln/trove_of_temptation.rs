// Generated from the card store by `just card header`: notes go below the end marker.
//! Trove of Temptation {3}{R}
//! Enchantment
//!
//! Each opponent must attack you or a planeswalker you control with at least one creature each
//! combat if able.
//! At the beginning of your end step, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TroveOfTemptation
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::MustAttackYouOrPlaneswalkers,
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TROVE: &str = Card::TroveOfTemptation;
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Trove of Temptation makes a Treasure, and one creature must attack")
            .battlefield(P0, &[TROVE])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(TREASURE, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
            ]),
        Scenario::new("a creature that can't attack isn't made to by Trove of Temptation")
            .battlefield(P0, &[TROVE])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).sick()])
            .at(1, P1, TurnStep::PrecombatMain)
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
    ];
}
