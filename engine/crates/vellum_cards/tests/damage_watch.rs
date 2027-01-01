//! Damage sources and recipients that change after the spell resolves.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    DecisionKind, GameFormat, ME, P0, P1, P2, Permanent, Player, Resolve, Scenario, THEM, TurnStep,
    Zone, advance_to, stack,
};
use vellum_scenario::run;

const HARM: &str = names::CHANNEL_HARM;
const BOND: &str = names::ARCBOND;
const RED: &str = names::MOUNTAIN;
const WHITE: &str = names::PLAINS;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;

fn play(scenario: &Scenario) {
    if let Err(failure) = run(&CARDS, scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

#[test]
fn an_illegal_target_stops_the_shield() {
    play(
        &Scenario::new("Remove the only target before the spell resolves")
            .battlefield(P0, &[WHITE; 7])
            .hand(P0, &[HARM, names::SWORDS_TO_PLOWSHARES])
            .battlefield(P1, &[BEARS, GIANT, RED, RED])
            .hand(P1, &[BOLT, BOLT])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(BEARS),
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets(BEARS),
                        Resolve,
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        Resolve,
                        ME.life(17),
                    ]
                },
            ),
    );
}

#[test]
fn a_returned_target_is_new_but_damage_is_still_prevented() {
    play(
        &Scenario::new("Flicker the chosen creature after the shield has begun")
            .battlefield(P0, &[WHITE; 7])
            .hand(P0, &[HARM, names::SWORDS_TO_PLOWSHARES])
            .battlefield(P1, &[BEARS, GIANT, WHITE, RED])
            .hand(P1, &[names::CLOUDSHIFT, BOLT])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(BEARS),
                        Resolve,
                        ME.passes(),
                        THEM.casts(names::CLOUDSHIFT),
                        THEM.targets(BEARS),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        Resolve,
                        ME.life(20),
                        THEM.controls(BEARS, 1),
                    ]
                },
            ),
    );
}

#[test]
fn only_the_chosen_shield_gets_the_damage() {
    play(
        &Scenario::new("The second of two shields prevents the hit")
            .battlefield(P0, &[WHITE; 12])
            .hand(P0, &[HARM, HARM])
            .battlefield(P1, &[BEARS, GIANT, RED])
            .hand(P1, &[BOLT])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(BEARS),
                        Resolve,
                        ME.casts(HARM),
                        ME.targets(GIANT),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        Resolve,
                        ME.chooses(DecisionKind::ChooseObject, GIANT),
                        ME.yes(),
                        ME.life(20),
                        THEM.controls(BEARS, 1),
                        THEM.has(Zone::Graveyard, GIANT, 1),
                    ]
                },
            ),
    );
}

#[test]
fn prevented_damage_never_reaches_the_watch() {
    play(
        &Scenario::new("The marked creature takes no damage")
            .battlefield(
                P0,
                &[
                    WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, RED, RED, RED, BEARS,
                ],
            )
            .hand(P0, &[HARM, BOND])
            .battlefield(P1, &[GIANT, RED])
            .hand(P1, &[BOLT])
            .actions(
                const {
                    &[
                        ME.casts(BOND),
                        ME.targets(BEARS),
                        Resolve,
                        ME.casts(HARM),
                        ME.targets(GIANT),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets(BEARS),
                        Resolve,
                        ME.no(),
                        stack(0),
                        ME.controls(BEARS, 1),
                        ME.life(20),
                        THEM.life(20),
                    ]
                },
            ),
    );
}

#[test]
fn the_shield_checks_current_control_on_both_sides() {
    play(
        &Scenario::new("Gain control of an opposing source and protect it immediately")
            .battlefield(
                P0,
                &[
                    WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, RED, RED, RED, RED, RED, RED, RED,
                    RED,
                ],
            )
            .hand(P0, &[HARM, names::ACT_OF_TREASON, BOLT])
            .battlefield(P1, &[names::PRODIGAL_SORCERER, GIANT, RED])
            .hand(P1, &[BOLT])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(GIANT),
                        Resolve,
                        ME.casts(names::ACT_OF_TREASON),
                        ME.targets(names::PRODIGAL_SORCERER),
                        Resolve,
                        ME.activates(names::PRODIGAL_SORCERER, 0),
                        ME.targets_player(ME),
                        Resolve,
                        ME.life(19),
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets(names::PRODIGAL_SORCERER),
                        Resolve,
                        ME.no(),
                        ME.controls(names::PRODIGAL_SORCERER, 1),
                    ]
                },
            ),
    );
}

#[test]
fn opposing_shields_can_each_offer_new_damage_until_one_player_declines() {
    play(
        &Scenario::new("Two shields protect each other's targets")
            .battlefield(P0, &[BEARS, WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, RED])
            .hand(P0, &[HARM, BOLT])
            .battlefield(P1, &[GIANT, WHITE, WHITE, WHITE, WHITE, WHITE, WHITE])
            .hand(P1, &[HARM])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(GIANT),
                        Resolve,
                        ME.passes(),
                        THEM.casts(HARM),
                        THEM.targets(BEARS),
                        Resolve,
                        ME.casts(BOLT),
                        ME.targets_player(THEM),
                        Resolve,
                        THEM.yes(),
                        ME.yes(),
                        THEM.no(),
                        THEM.life(20),
                        ME.controls(BEARS, 1),
                        THEM.controls(GIANT, 1),
                        stack(0),
                    ]
                },
            ),
    );
}

#[test]
fn lethal_damage_to_a_token_hits_each_player_for_the_full_amount() {
    play(
        &Scenario::new("A departed token deals damage to three players")
            .seats(3)
            .format(GameFormat::Commander)
            .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
            .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
            .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
            .battlefield(P0, &[RED; 4])
            .hand(P0, &[BOND, BOLT])
            .permanents(P1, const { &[Permanent::token("Soldier Token")] })
            .library(P1, &[names::RAISE_THE_ALARM])
            .battlefield(P2, &[BEARS])
            .actions(
                const {
                    &[
                        ME.casts(BOND),
                        ME.targets("Soldier Token"),
                        Resolve,
                        ME.casts(BOLT),
                        ME.targets("Soldier Token"),
                        Resolve,
                        stack(1),
                        Resolve,
                        ME.life(37),
                        Player(P1).life(37),
                        Player(P2).life(37),
                        Player(P2).has(Zone::Graveyard, BEARS, 1),
                    ]
                },
            ),
    );
}

#[test]
fn damage_that_cannot_be_prevented_offers_nothing() {
    play(
        &Scenario::new("Stomp prevents the shield from offering damage")
            .battlefield(P0, &[WHITE; 7])
            .hand(P0, &[HARM, names::SWORDS_TO_PLOWSHARES])
            .battlefield(P1, &[BEARS, GIANT, RED, RED])
            .hand(P1, &[names::BONECRUSHER_GIANT])
            .actions(
                const {
                    &[
                        ME.casts(HARM),
                        ME.targets(BEARS),
                        Resolve,
                        ME.passes(),
                        THEM.casts_face(names::BONECRUSHER_GIANT, vellum_card::FaceIx::BACK),
                        THEM.targets_player(ME),
                        Resolve,
                        ME.life(18),
                        THEM.controls(BEARS, 1),
                    ]
                },
            ),
    );
}

#[test]
fn simultaneous_damage_to_two_permanents_is_one_offer() {
    play(
        &Scenario::new("Two creatures contribute two damage each")
            .battlefield(P0, &[RED, RED, names::CRAW_WURM])
            .hand(P0, &[names::PYROCLASM])
            .battlefield(
                P1,
                &[WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, GIANT, BEARS],
            )
            .hand(P1, &[HARM])
            .actions(
                const {
                    &[
                        ME.casts(names::PYROCLASM),
                        THEM.casts(HARM),
                        THEM.targets(names::CRAW_WURM),
                        Resolve,
                        Resolve,
                        THEM.yes(),
                        THEM.controls(BEARS, 1),
                        THEM.controls(GIANT, 1),
                        ME.has(Zone::Graveyard, names::CRAW_WURM, 1),
                    ]
                },
            ),
    );
}

#[test]
fn a_phased_out_source_still_deals_its_damage() {
    play(
        &Scenario::new("The creature phases out with its damage ability on the stack")
            .battlefield(P0, &[RED, RED, RED, RED, names::ISLAND, GIANT])
            .hand(P0, &[BOND, names::SHOCK, names::SLIP_OUT_THE_BACK])
            .battlefield(P1, &[BEARS])
            .actions(
                const {
                    &[
                        ME.casts(BOND),
                        ME.targets(GIANT),
                        Resolve,
                        ME.casts(names::SHOCK),
                        ME.targets(GIANT),
                        Resolve,
                        stack(1),
                        ME.casts(names::SLIP_OUT_THE_BACK),
                        ME.targets(GIANT),
                        Resolve,
                        Resolve,
                        ME.life(18),
                        THEM.life(18),
                        THEM.has(Zone::Graveyard, BEARS, 1),
                    ]
                },
            ),
    );
}

/// Combat damage makes Serra Ascendant's life total stale in the layers, and Dragon Cultist has
/// the game record who controlled each source of damage. The engine used to ask for the
/// attacker's controller after the damage, and hit its stale-layers assertion.
#[test]
fn damage_by_a_controlled_source_is_recorded_beside_a_life_total_static() {
    play(
        &Scenario::new("Attack a Serra Ascendant player with Dragon Cultist in the game")
            .battlefield(P0, &[BEARS])
            .library(P0, &[names::DRAGON_CULTIST])
            .battlefield(P1, &[names::SERRA_ASCENDANT])
            .actions(
                const {
                    &[
                        ME.attacks_with(BEARS),
                        THEM.answers(DecisionKind::Blocker, vellum_scenario_types::Pick::Done),
                        advance_to(1, TurnStep::PostcombatMain),
                        THEM.life(18),
                    ]
                },
            ),
    );
}
