// Generated from the card store by `just card header`: notes go below the end marker.
//! Skophos Maze-Warden {3}{R}
//! Creature — Minotaur Warrior, 3/4
//!
//! {1}: This creature gets +1/-1 until end of turn.
//! Whenever another creature becomes the target of an ability of a land you control named Labyrinth
//! of Skophos, you may have this creature fight that creature. (Each deals damage equal to its
//! power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A land you control named Labyrinth of Skophos".
const LABYRINTH: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
    Filter::Named("Labyrinth of Skophos"),
]);

pub static CARD: CardDef = Printed::SkophosMazeWarden
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::becomes_target_of_ability_from(
            vellum_card::Subject::Another(creature()),
            &LABYRINTH,
        ))
        .effect(&may(you(), &fight(this(), Objects::TriggeredOn))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Skophos Maze-Warden fights a creature the Labyrinth targets")
            .interaction(&[Card::LabyrinthOfSkophos])
            .battlefield(
                P0,
                &[
                    Card::SkophosMazeWarden,
                    Card::LabyrinthOfSkophos,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.activates(Card::LabyrinthOfSkophos, 1),
                Resolve,
                ME.yes(),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Skophos Maze-Warden ignores another source's ability")
            .interaction(&[Card::AnabaShaman])
            .battlefield(
                P0,
                &[
                    Card::SkophosMazeWarden,
                    Card::AnabaShaman,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.activates(Card::AnabaShaman, 0),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 1),
                // Needs priority, which an offer to fight would hold back.
                ME.activates(Card::SkophosMazeWarden, 0),
            ]),
    ];
}
