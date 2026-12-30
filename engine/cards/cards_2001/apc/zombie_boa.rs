// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Boa {4}{B}
//! Creature — Zombie Snake, 3/3
//!
//! {1}{B}: Choose a color. Whenever this creature becomes blocked by a creature of that color this
//! turn, destroy that creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieBoa
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .as_a_sorcery()
            .effect(&sequence(&[
                choose_value(Players::You, ChosenKind::Color),
                grant_trigger(1),
            ])),
        Ability::triggered(
            &Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE))
                .of_the_chosen_color()
                .until(Duration::EndOfTurn),
        )
        .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A blocker of the chosen color is destroyed")
            .interaction(&[Card::MerfolkOfThePearlTrident])
            .battlefield(P0, &[Card::ZombieBoa, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Card::MerfolkOfThePearlTrident])
            .actions(&[
                ME.activates(Card::ZombieBoa, 0),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                ME.attacks_with(Card::ZombieBoa),
                THEM.chooses(DecisionKind::Blocker, Card::MerfolkOfThePearlTrident),
                Resolve,
                THEM.has(Zone::Graveyard, Card::MerfolkOfThePearlTrident, 1),
            ]),
    ];
}
