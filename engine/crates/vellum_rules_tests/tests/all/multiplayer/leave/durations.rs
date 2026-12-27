//! Effects that last until a point in the next turn of a player who has left (CR 800.4m).

use vellum_card::effect::build::{change_rule, permanents};
use vellum_card::{Filter, Governed, RuleChange, When};

use super::*;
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
