// Generated from the card store by `just card header`: notes go below the end marker.
//! The Prismatic Piper {5}
//! Legendary Creature — Shapeshifter, 3/3
//!
//! If The Prismatic Piper is your commander, choose a color before the game begins. The Prismatic
//! Piper is the chosen color.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThePrismaticPiper
    .abilities(&[
        Ability::choose_commander_color(),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PIPER: &str = Card::ThePrismaticPiper;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Prismatic Piper keeps its chosen color in every zone")
                .format(GameFormat::Commander)
                .commander_color(P0, Colors::RED)
                .at(1, P0, TurnStep::PrecombatMain)
                .command_zone(P0, &[PIPER])
                .command_zone(P1, &[Prop::Vanilla])
                .battlefield(P0, &[MOUNTAIN; 5])
                .actions(&[
                    ME.casts(PIPER),
                    Resolve,
                    ME.colored(Zone::Battlefield, PIPER, Colors::RED),
                ]),
        ];
}
