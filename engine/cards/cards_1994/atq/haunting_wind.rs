// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Wind {3}{B}
//! Enchantment
//!
//! Whenever an artifact becomes tapped or a player activates an artifact's ability without {T} in
//! its activation cost, this enchantment deals 1 damage to that artifact's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);

static ACTIVATES: Trigger = Trigger::activates_without_tap_of(Players::EachPlayer, ARTIFACT);

pub static CARD: CardDef = Printed::HauntingWind
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_tapped(vellum_card::Subject::A(ARTIFACT)).also(&ACTIVATES) },
    )
    .effect(&deal_damage_to(
        Players::ControllerOf(Objects::TriggeredOn),
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIND: &str = Card::HauntingWind;
    const IRONWORKS: &str = Card::KrarkClanIronworks;
    const STONE: &str = Card::MindStone;
    const ENGINE: &str = Card::DragonEngine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("A mana ability without {T} deals damage to the artifact's controller")
            .interaction(&[IRONWORKS, STONE])
            .battlefield(P0, &[WIND, IRONWORKS, STONE])
            .actions(&[
                ME.activates(IRONWORKS, 0),
                ME.picks(STONE),
                Resolve,
                ME.life(19),
                THEM.life(20),
            ]),
        Scenario::setup()
            .titled("Two artifacts that attack together trigger once each")
            .interaction(&[ENGINE])
            .battlefield(P0, &[WIND, ENGINE, ENGINE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ENGINE),
                ME.attacks_with(ENGINE),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
