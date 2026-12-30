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
