//! "This turn, creatures can't block unless their controller pays {X} for each blocking creature they
//! control" (`Governed::BlockCostBy`), with several defending players. P0 is the active player.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::Amount;

static TAX: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::BlockCostBy(&Amount::Fixed(1)),
    when: When::AsUsual,
};
/// An X of 0.
static FREE: RuleChange = RuleChange {
    what: Governed::BlockCostBy(&Amount::Fixed(0)),
    ..TAX
};
static WAIVE: Ability =
    Ability::activated(Cost::NONE).effect(&change_rule(&FREE, Duration::EndOfTurn));
static LURES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBlock(Objects::This),
    when: When::AsUsual,
};
pub(super) static LURE: CardDef = vellum_card::card(
    "Test Bait",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&LURES)])
        .power_toughness(1, 1)],
);
static TAXES: Ability =
    Ability::activated(Cost::NONE).effect(&change_rule(&TAX, Duration::EndOfTurn));
pub(super) static TAXER: CardDef = vellum_card::card(
    "Test Taxer",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[TAXES, WAIVE])],
);

fn blocks_offered(d: &Decision<Large>) -> usize {
    (d.candidates.options())
        .filter(|option| matches!(option, Opt::Block(_)))
        .count()
}

fn tapped(g: &Pod, slots: &[Slot]) -> usize {
    (slots.iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

/// Each effect adds its own {1}, whoever's creature blocks and whenever it arrived, and each
/// defending player pays for their own creatures: P1 has the mana for one creature, and P2 for none.
#[test]
fn each_defending_player_pays_the_sum_for_their_own_creatures() {
    let mut g = pod(3);
    let taxer = g.put(Seat::P0, "Test Taxer");
    let attackers = [Seat::P1, Seat::P2].map(|at| (g.put(Seat::P0, "Test Bear"), at));
    g.resolve(taxer, &TAXES, None);
    g.resolve(taxer, &TAXES, None);
    let first = g.put(Seat::P1, "Test Bear");
    g.put(Seat::P1, "Test Bear");
    let lands = [0; 3].map(|_| g.put(Seat::P1, "Test Land"));
    g.put(Seat::P2, "Test Bear");
    let other = g.put(Seat::P2, "Test Land");
    g.attack(&attackers);
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(d.player, Seat::P1);
    assert!(blocks_offered(&d) > 0);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::Block(first));
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::BlockTarget {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            continue;
        }
        // Three lands pay {2} once, not twice, and P2's one land pays for no creature.
        assert_ne!(d.kind, DecisionKind::Blocker, "{d:?}");
        break;
    }
    assert!(g.s.object(first).is_blocking());
    assert_eq!(tapped(&g, &lands), 2);
    assert_eq!(tapped(&g, &[other]), 0);
}

/// With an X of 0 a creature blocks for nothing, but its controller still chooses whether to pay that
/// ([CR 509.1c]): "If a creature can't block unless a player pays a cost, that player is not required
/// to pay that cost, even if blocking with that creature would increase the number of requirements
/// being obeyed."
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[test]
fn a_tax_of_nothing_asks_no_mana_and_frees_a_creature_that_must_block() {
    for waived in [false, true] {
        let mut g = pod(3);
        let taxer = g.put(Seat::P0, "Test Taxer");
        let bait = g.put(Seat::P0, "Test Bait");
        let blocker = g.put(Seat::P1, "Test Bear");
        g.put(Seat::P1, "Test Bear");
        if waived {
            g.resolve(taxer, &WAIVE, None);
        }
        g.attack(&[(bait, Seat::P1)]);
        loop {
            let d = g.decide();
            if g.s.turn().step() > TurnStep::DeclareBlockers {
                // Both have to block, so nothing was asked.
                assert!(!waived);
                break;
            }
            if d.kind == DecisionKind::Blocker {
                assert_eq!(d.candidates.options().any(|o| o == Opt::Done), waived);
                verify_all_paths(&g.s, &g.t);
                if !waived {
                    break;
                }
                g.pick(&d, Opt::Block(blocker));
                assert!(g.s.object(blocker).is_blocking());
                break;
            }
            g.pick(&d, Opt::Pass);
        }
    }
}
