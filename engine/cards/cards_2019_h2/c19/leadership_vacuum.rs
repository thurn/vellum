// Generated from the card store by `just card header`: notes go below the end marker.
//! Leadership Vacuum {2}{U}
//! Instant
//!
//! Target player returns each commander they control from the battlefield to the command zone.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadershipVacuum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            return_to_command_zone(permanents_controlled_by(
                &target_player(),
                Filter::Commander,
            )),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VACUUM: &str = Card::LeadershipVacuum;
    const COMMANDER: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const ISLAND: &str = Card::Island;

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[Prop::GreenCreature])
        .commander(P1, COMMANDER)
        .commander(P2, OTHER)
        .hand(P0, &[VACUUM])
        .library(P0, &[ISLAND; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("only the target player's commander returns, and the caster draws")
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[COMMANDER, OTHER])
            .battlefield(P2, &[OTHER])
            .actions(&[
                ME.casts(VACUUM),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Command, COMMANDER, 1),
                THEM.controls(OTHER, 1),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
        POD.titled("both of two partners return")
            .commander(P1, OTHER)
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[COMMANDER, OTHER])
            .battlefield(P2, &[OTHER])
            .actions(&[
                ME.casts(VACUUM),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Command, COMMANDER, 1),
                THEM.has(Zone::Command, OTHER, 1),
            ]),
        Scenario::new("a commander the target stole goes to its owner's command zone")
            .interaction(&[Card::ControlMagic])
            .format(GameFormat::Commander)
            .at(2, P1, TurnStep::PrecombatMain)
            .commander(P0, COMMANDER)
            .command_zone(P1, &[OTHER])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, COMMANDER])
            .battlefield(P1, &[ISLAND; 4])
            .hand(P0, &[VACUUM])
            .hand(P1, &[Card::ControlMagic])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                THEM.casts(Card::ControlMagic),
                ME.passes(),
                ME.casts(VACUUM),
                ME.targets_player(THEM),
                ME.has(Zone::Command, COMMANDER, 1),
                THEM.has(Zone::Graveyard, Card::ControlMagic, 1),
            ]),
        POD.titled("a player with no commander on the battlefield still lets its caster draw")
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[OTHER])
            .library(P1, &[COMMANDER])
            .battlefield(P2, &[OTHER])
            .actions(&[
                ME.casts(VACUUM),
                ME.targets_player(THEM),
                Resolve,
                THEM.controls(OTHER, 1),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
    ];
}
