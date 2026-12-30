// Generated from the card store by `just card header`: notes go below the end marker.
//! Faceless One {5}
//! Legendary Enchantment Creature — Background, 3/3
//!
//! If Faceless One is your commander, choose a color before the game begins. Faceless One is the
//! chosen color.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FacelessOne
    .abilities(&[
        Ability::choose_commander_color(),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FACELESS: &str = Card::FacelessOne;
    const WILSON: &str = Card::WilsonRefinedGrizzly;
    const DOUBLE: &str = Card::SparkDouble;
    const DUST: &str = Card::AllIsDust;
    const BLAST: &str = Card::BlueElementalBlast;
    const SIGNET: &str = Card::ArcaneSignet;
    const BOLT: &str = Card::LightningBolt;
    const ISLAND: &str = Card::Island;
    /// The commander of the other player.
    const RAGAVAN: &str = Card::RagavanNimblePilferer;

    /// P0 chose red for Faceless One, their only commander, which starts in the command zone.
    const RED_FACELESS: Scenario = Scenario::new("red Faceless One")
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[FACELESS])
        .command_zone(P1, &[RAGAVAN])
        .commander_color(P0, Colors::RED);

    pub const SCENARIOS: &[Scenario] = &[
        RED_FACELESS
            .titled("Faceless One is a red spell, so Blue Elemental Blast counters it")
            .interaction(&[RAGAVAN, BLAST])
            .battlefield(P0, &[ISLAND; 5])
            .battlefield(P1, &[ISLAND])
            .hand(P1, &[BLAST])
            .actions(&[
                ME.casts(FACELESS),
                THEM.casts(BLAST),
                // Countered, it would go to the graveyard, so its owner is asked.
                ME.yes(),
                ME.has(Zone::Command, FACELESS, 1),
            ]),
        // It starts on the battlefield because Forge forgets the color when it is cast.
        RED_FACELESS
            .titled("a copy of Faceless One doesn't have its chosen color")
            .interaction(&[RAGAVAN, DOUBLE, DUST])
            .command_zone(P0, &[])
            .commander(P0, FACELESS)
            .battlefield(
                P0,
                &[
                    FACELESS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                    ISLAND, ISLAND, ISLAND,
                ],
            )
            .hand(P0, &[DOUBLE, DUST])
            .actions(&[
                ME.casts(DOUBLE),
                Resolve,
                ME.picks_up_to(FACELESS),
                ME.controls(FACELESS, 2),
                ME.casts(DUST),
                Resolve,
                ME.yes(),
                // Only the red one is sacrificed, and goes back to the command zone.
                ME.controls(FACELESS, 1),
                ME.has(Zone::Command, FACELESS, 1),
            ]),
        RED_FACELESS
            .titled("the color of Faceless One is in its owner's color identity")
            .interaction(&[RAGAVAN, SIGNET, BOLT])
            .battlefield(P0, &[SIGNET])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(37),
            ]),
        // Wilson is green, so the red mana is of the color chosen for its Background.
        Scenario::new("Faceless One as a Background adds its color to the joint identity")
            .interaction(&[RAGAVAN, WILSON, SIGNET, BOLT])
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[WILSON, FACELESS])
            .command_zone(P1, &[RAGAVAN])
            .commander_color(P0, Colors::RED)
            .battlefield(P0, &[SIGNET])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(37),
            ]),
    ];
}
