//! Effects that last until a point in the next turn of a player who has left (CR 800.4m).

use vellum_card::effect::build::{change_rule, permanents};
use vellum_card::{Filter, Governed, RuleChange, When};

use super::*;
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::combat_rules::combat_bans_from_effects;

impl Pod {
    /// Plays on with no attack until a player receives priority in the turn `number`.
    fn play_until_turn(&mut self, number: u16) {
        for _ in 0..50 {
            let d = self.pass_until(|s| s.turn().number() == number);
            if d.kind == DecisionKind::Priority {
                return;
            }
            if d.kind == DecisionKind::Attacker {
                self.pick(&d, Opt::Done);
            } else {
                apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
            }
        }
        panic!("turn {number} never began");
    }
}

/// "Target creature gets +2/+2 [until a point in your next turn]."
macro_rules! lasting {
    ($duration:expr) => {
        Ability::activated(vellum_card::Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                $duration,
            ))
    };
}

static TO_NEXT_TURN: Ability = lasting!(Duration::UntilYourNextTurn);
static TO_NEXT_END_STEP: Ability = lasting!(Duration::UntilYourNextEndStep);
static THROUGH_NEXT_TURN: Ability = lasting!(Duration::EndOfYourNextTurn);

/// CR 800.4m: an effect that lasts until a player's next turn, or until a point in it, lasts
/// after they leave until that turn would have begun. P0's effect is on P1's creature through the
/// turns of P1, P2 and P3, and is gone as P1's next turn begins in place of P0's.
#[test]
fn an_effect_until_a_departed_players_next_turn_ends_as_that_turn_would_have_begun() {
    for ability in [&TO_NEXT_TURN, &TO_NEXT_END_STEP, &THROUGH_NEXT_TURN] {
        let mut g = pod(4);
        g.hold();
        let source = g.put(Seat::P0, "Test Bear");
        let bear = g.put(Seat::P1, "Test Bear");
        // It begins in P1's turn, so that P0's next end step is not the one of the same turn.
        g.play_until_turn(2);
        g.resolve(source, ability, bear);
        assert_eq!(g.s.derived(bear).power.to_i64(), 4);
        g.concede(Seat::P0);
        for (turn, active, power) in [(3, Seat::P2, 4), (4, Seat::P3, 4), (5, Seat::P1, 2)] {
            g.play_until_turn(turn);
            assert_eq!((g.s.turn().number(), g.s.turn().active()), (turn, active));
            g.refresh();
            assert_eq!(g.s.derived(bear).power.to_i64(), power, "turn {turn}");
        }
    }
}

/// CR 702.26n: a permanent that phased out under a player who has left "phases in during the next
/// untap step after that player's next turn would have begun". P1's artifact creature, attached to
/// P2's creature, phases out under P0, who then leaves. P2's creature phases out after it, and P1's
/// phases in without waiting for that one, though P1 is its base controller.
#[test]
fn an_attachment_that_phased_out_under_a_departed_player_does_not_wait_for_its_host() {
    let mut g = pod(3);
    g.hold();
    let source = g.put(Seat::P0, "Test Bear");
    let worn = g.put(Seat::P1, "Test Myr");
    let host = g.put(Seat::P2, "Test Bear");
    g.resolve(source, &TREASON, worn);
    assert_eq!(g.s.controller(worn), Seat::P0);
    g.s.board().attach(worn, host);
    g.refresh();
    let out = g.s.permanents_in(Bitboard::single(worn));
    g.s.phase_out(&g.t, out).unwrap();
    g.refresh();
    g.concede(Seat::P0);
    g.play_until_turn(3);
    assert!(g.s.phased_out().contains(worn));
    g.refresh();
    let out = g.s.permanents_in(Bitboard::single(host));
    g.s.phase_out(&g.t, out).unwrap();
    g.refresh();
    g.play_until_turn(4);
    assert_eq!(g.s.turn().active(), Seat::P1);
    assert_eq!(g.s.phased_out(), Bitboard::single(host));
}

/// "Creatures other than target creature can't attack this turn."
pub(super) static WARNER: CardDef = vellum_card::card(
    "Test Warner",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(vellum_card::Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::OneOf(&target())),
                    ]))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ))],
        ..Face::EMPTY
    }],
);

/// A ban on creatures is not an effect on the player who made it, so it lasts the turn though they
/// have left (see CR 611.2c), and still leaves out the creature it named.
#[test]
fn a_ban_on_all_creatures_but_one_outlasts_the_player_who_made_it() {
    let mut g = pod(4);
    let source = g.put(Seat::P0, WARNER.name);
    let spared = g.put(Seat::P1, "Test Bear");
    let other = g.put(Seat::P2, "Test Bear");
    g.resolve(source, &WARNER.faces[0].abilities[0], spared);
    let banned = |g: &Pod, slot| combat_bans_from_effects(&g.s, &g.t, slot).attack;
    assert!(banned(&g, other) && !banned(&g, spared));
    g.concede(Seat::P0);
    assert!(banned(&g, other) && !banned(&g, spared));
}

static HAZE_SHIELD: Ability = Ability::activated(vellum_card::Cost::NONE).effect(
    &vellum_card::prelude::prevent_all_combat_damage(
        Objects::Other(&vellum_card::prelude::permanents(creature())),
        vellum_card::PreventSide::By,
    ),
);

/// "Prevent all combat damage that other creatures would deal this turn."
pub(super) static HAZE: CardDef = CardDef {
    name: "Test Haze",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[HAZE_SHIELD],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// CR 800.4a ends the effects that give a player who leaves control of something, and no others. So
/// a shield about creatures lasts through the turn after its controller has left.
#[test]
fn a_shield_about_creatures_outlasts_its_controller() {
    for (shielded, life) in [(false, 18), (true, 20)] {
        let mut g = pod(4);
        // A player who can act is asked in each turn, so the test sees the next one begin.
        g.put(Seat::P3, "Test Slide");
        let haze = g.put(Seat::P1, HAZE.name);
        let bear = g.put(Seat::P0, "Test Bear");
        if shielded {
            g.resolve_as(haze, Seat::P1, &HAZE_SHIELD, None);
        }
        g.concede(Seat::P1);
        g.attack(bear, Seat::P2);
        g.play_until_turn(2);
        assert_eq!(g.life(Seat::P2), life, "shielded: {shielded}");
    }
}

/// "Prevent all combat damage that would be dealt this turn by creatures other than target creature."
static ALL_BUT_ONE_SHIELD: Ability = Ability::activated(vellum_card::Cost::NONE)
    .targeting(&[TargetSpec::creature()])
    .effect(&vellum_card::prelude::prevent_all_combat_damage(
        permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::OneOf(&target())),
        ])),
        vellum_card::PreventSide::By,
    ));

/// Vine Snare's shape: "Prevent all combat damage that would be dealt this turn by creatures with
/// power 4 or less."
static POWER_FOUR_SHIELD: Ability =
    Ability::activated(vellum_card::Cost::NONE).effect(&vellum_card::prelude::prevent_damage(
        vellum_card::Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            vellum_card::prelude::power_at_most(4),
        ]))),
        vellum_card::Prevention::All,
        None,
        vellum_card::PreventSide::By,
        true,
    ));

/// Fog's shape: "Prevent all combat damage that would be dealt this turn."
static FOG_SHIELD: Ability =
    Ability::activated(vellum_card::Cost::NONE).effect(&vellum_card::prelude::prevent_damage(
        vellum_card::Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
        vellum_card::Prevention::All,
        None,
        vellum_card::PreventSide::To,
        true,
    ));

/// "Prevent all combat damage that would be dealt to you this turn."
static SELF_SHIELD: Ability =
    Ability::activated(vellum_card::Cost::NONE).effect(&vellum_card::prelude::prevent_damage(
        vellum_card::Recipients::Players(Players::You),
        vellum_card::Prevention::All,
        None,
        vellum_card::PreventSide::To,
        true,
    ));

pub(super) static SHIELDS: CardDef = CardDef {
    name: "Test Shields",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            ALL_BUT_ONE_SHIELD,
            POWER_FOUR_SHIELD,
            FOG_SHIELD,
            SELF_SHIELD,
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A shield that prevents combat damage by "creatures other than target creature" (`ShieldFilter::Linked`
/// with `ShieldScope::CombatBy`) is stored on its controller, but is about the creatures and not about
/// protecting that player, so it lasts through the turn after they leave (CR 800.4a).
#[test]
fn a_shield_on_creatures_other_than_target_outlasts_its_controller() {
    let mut g = pod(3);
    g.put(Seat::P2, "Test Slide");
    let source = g.put(Seat::P1, SHIELDS.name);
    let spared = g.put(Seat::P0, "Test Bear");
    let covered = g.put(Seat::P0, "Test Bear");
    g.resolve_as(
        source,
        Seat::P1,
        &SHIELDS.faces[0].abilities[0],
        Some(spared),
    );
    g.concede(Seat::P1);
    let d = g.pass_until(|_| false);
    assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
    g.pick(&d, Opt::attack(spared));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
    g.pick(&d, Opt::attack(covered));
    g.play_until_turn(2);
    // Only the spared bear deals 2 combat damage; the other bear's damage is prevented.
    assert_eq!(g.life(Seat::P2), 18);
}

/// In a three-player game, a filtered group shield (Vine Snare's shape) and the permanent half of a
/// Fog-like shield outlast the player who created them, while a shield protecting the departed player
/// themselves ends when they leave (CR 800.4a).
#[test]
fn group_and_fog_shields_outlast_departed_caster_while_self_shield_ends() {
    // Filtered group (Vine Snare's shape): P1 casts it and leaves; P0's 2/2 deals no combat damage to P2.
    let mut g = pod(3);
    g.put(Seat::P2, "Test Slide");
    let source = g.put(Seat::P1, SHIELDS.name);
    let bear = g.put(Seat::P0, "Test Bear");
    g.resolve_as(source, Seat::P1, &SHIELDS.faces[0].abilities[1], None);
    g.concede(Seat::P1);
    let d = g.pass_until(|_| false);
    assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
    g.pick(&d, Opt::attack(bear));
    g.play_until_turn(2);
    assert_eq!(g.life(Seat::P2), 20);

    // Fog's shape: P1 casts it and leaves; P0's 2/2 and P2's blocking 2/2 both survive combat.
    let mut g = pod(3);
    g.put(Seat::P2, "Test Slide");
    let source = g.put(Seat::P1, SHIELDS.name);
    let attacker = g.put(Seat::P0, "Test Bear");
    let blocker = g.put(Seat::P2, "Test Bear");
    g.resolve_as(source, Seat::P1, &SHIELDS.faces[0].abilities[2], None);
    g.concede(Seat::P1);
    let d = g.pass_until(|_| false);
    assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
    g.pick(&d, Opt::attack(attacker));
    let d = g.pass_until(|_| false);
    assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
    g.pick(&d, Opt::Block(blocker));
    let d = g.decide();
    if d.kind == DecisionKind::Blocker {
        g.pick(&d, Opt::Done);
    }
    g.play_until_turn(2);
    assert_eq!(g.zone(attacker), Zone::Battlefield);
    assert_eq!(g.zone(blocker), Zone::Battlefield);

    // A shield that protects only the departed player ends when they leave.
    let mut g = pod(3);
    let source = g.put(Seat::P1, SHIELDS.name);
    g.resolve_as(source, Seat::P1, &SHIELDS.faces[0].abilities[3], None);
    assert!(g.s.has_prevention_shields());
    g.concede(Seat::P1);
    assert!(!g.s.has_prevention_shields());
}
