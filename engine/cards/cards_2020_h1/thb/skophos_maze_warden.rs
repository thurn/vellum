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

    const WARDEN: &str = Card::SkophosMazeWarden;
    const LABYRINTH: &str = Card::LabyrinthOfSkophos;
    const STRIP: &str = Card::StripMine;
    const BEND: &str = Card::BoltBend;
    const MIRROR: &str = Card::MirageMirror;
    const MOUNTAIN: &str = Card::Mountain;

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
        // The Labyrinth is destroyed in response to its own ability, whose target then changes. It
        // was a land its controller controlled named Labyrinth of Skophos as it left (CR 608.2h).
        Scenario::new("Skophos Maze-Warden sees a destroyed Labyrinth's ability change targets")
            .interaction(&[LABYRINTH, STRIP, BEND])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[
                    WARDEN, LABYRINTH, STRIP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                    MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .hand(P0, &[BEND])
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                ],
            )
            // A spell for which the attacker is given priority under Bolt Bend.
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.attacks_with(Prop::Flier),
                ME.activates(LABYRINTH, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.no(),
                ME.activates(STRIP, 1),
                ME.targets(LABYRINTH),
                Resolve,
                THEM.passes(),
                ME.casts(BEND),
                Resolve,
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.yes(),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // The card in the graveyard is Mirage Mirror, but the permanent that left was a land
        // named Labyrinth of Skophos.
        Scenario::new("Skophos Maze-Warden sees the ability of a destroyed copy of the Labyrinth")
            .interaction(&[LABYRINTH, STRIP, BEND, MIRROR])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[
                    WARDEN, MIRROR, STRIP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                    MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .hand(P0, &[BEND])
            .battlefield(
                P1,
                &[
                    LABYRINTH,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                ],
            )
            // A spell for which the attacker is given priority under Bolt Bend.
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.activates(MIRROR, 0),
                ME.targets(LABYRINTH),
                Resolve,
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.attacks_with(Prop::Flier),
                ME.activates(LABYRINTH, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.no(),
                ME.activates(STRIP, 1),
                ME.targets(LABYRINTH),
                Resolve,
                THEM.passes(),
                ME.casts(BEND),
                Resolve,
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.yes(),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Vanilla, 1),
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
