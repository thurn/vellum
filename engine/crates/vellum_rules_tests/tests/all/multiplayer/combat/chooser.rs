//! A player who chooses how other players' creatures block (`Governed::ChooseBlocks`), beside the
//! requirement that those creatures block (`Governed::BlocksAnyIfAble` of a group), and a rule for
//! the player that one attacking creature attacks (`Players::DefendingPlayer`). P0 is the active
//! player in every game.

use super::*;
use crate::facade::card::ManaCost;
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, RuleKind};
use vellum_card::{Condition, CostPart, Purpose};

/// "Creatures your opponents control block this turn if able, ..."
static THEY_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    when: When::AsUsual,
};
/// "... and you choose how those creatures block."
static YOU_CHOOSE: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};
static COMMANDS: Effect = Effect::Sequence(&[
    change_rule(&THEY_BLOCK, Duration::EndOfTurn),
    change_rule(&YOU_CHOOSE, Duration::EndOfTurn),
]);
pub(super) static COMMAND: Ability = Ability::activated(Cost::NONE).effect(&COMMANDS);
pub(super) static CHIEF: CardDef = vellum_card::card(
    "Test Chief",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[COMMAND])],
);

/// "As long as this creature is attacking, creatures can't block unless their controller pays {1}
/// for each of those creatures."
static ONE_EACH: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::BlockCost(ManaCost::generic(1)),
    when: When::AsUsual,
};
pub(super) static USHER: CardDef = vellum_card::card(
    "Test Usher",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&ONE_EACH)
            .only_if(&Condition::Is(Objects::This, Filter::Attacking))])
        .power_toughness(0, 5)],
);

const fn owed_for_the_strong(cost: &'static CostPart) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::BlockCostAgainst {
            blockers: Objects::This,
            attackers: &const { vellum_card::filter::stat::power_at_least(1) },
            cost,
        },
        when: When::AsUsual,
    }
}
/// "This creature can't block creatures with power 1 or greater unless you pay {1}.", and the same of 2
/// life.
pub(super) static FAINT: CardDef = vellum_card::card(
    "Test Faint",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::rule_change(
                &const { owed_for_the_strong(&CostPart::GenericFor(&Amount::Fixed(1))) },
            ),
            Ability::rule_change(&const { owed_for_the_strong(&CostPart::Life(2)) }),
        ])
        .power_toughness(1, 1)],
);

/// "As long as this creature is attacking, defending player can't cast spells."
static NO_SPELLS: RuleChange = RuleChange {
    players: Players::DefendingPlayer,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};
pub(super) static WARDEN: CardDef = vellum_card::card(
    "Test Warden",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&NO_SPELLS)
            .only_if(&Condition::Is(Objects::This, Filter::Attacking))])
        .power_toughness(0, 5)],
);

fn who(d: &Decision<Large>) -> (DecisionKind, Seat, Seat) {
    (d.kind, d.player, d.decider)
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// The players who can't cast spells now.
fn silenced(g: &mut Pod) -> Vec<Seat> {
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let kind = g.t.rules_of(RuleKind::CantCast);
    (g.s.players().in_seat_order())
        .filter(|&player| !g.s.rules_for(player).common(kind).is_empty())
        .collect()
}

/// Passes until something else than priority is asked in the declare blockers step, or `None` once
/// the step is over.
fn blocks_asked(g: &mut Pod) -> Option<Decision<Large>> {
    loop {
        let d = g.decide();
        if g.s.turn().step() > TurnStep::DeclareBlockers || g.s.turn().number() > 1 {
            return None;
        }
        if d.kind != DecisionKind::Priority {
            return Some(d);
        }
        g.pick(&d, Opt::Pass);
    }
}

/// Each defending player's creatures block, and the player who made the change chooses which
/// attacker of that defending player each blocks. A creature that came later must block too
/// (CR 611.2c), and a declaration without it is not offered (CR 509.1c).
#[test]
fn another_player_chooses_each_defending_players_blocks() {
    let mut g = pod(4);
    let chief = g.put(Seat::P0, "Test Chief");
    let at_p1 = g.put(Seat::P0, "Test Bear");
    let other_at_p1 = g.put(Seat::P0, "Test Warden");
    let at_p3 = g.put(Seat::P0, "Test Bear");
    let theirs = g.put(Seat::P1, "Test Bear");
    g.resolve(chief, &COMMAND, None);
    let late = g.put(Seat::P1, "Test Raider");
    let p3s = g.put(Seat::P3, "Test Bear");
    g.attack(&[
        (at_p1, Seat::P1),
        (other_at_p1, Seat::P1),
        (at_p3, Seat::P3),
    ]);
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(who(&d), (DecisionKind::Blocker, Seat::P1, Seat::P0));
    // Creature choices follow slot order regardless of when each creature entered.
    let offered = options(&d);
    for opt in [Opt::Block(theirs), Opt::Block(late)] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert_eq!(offered.len(), 2, "{offered:?}");
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::Block(theirs));
    let aim = g.decide();
    assert_eq!(who(&aim), (DecisionKind::BlockTarget, Seat::P1, Seat::P0));
    assert_eq!(aim.candidates.len(), 2);
    let i = (0..2).find(|&i| aim.candidates.object(Choice(i)) == Some(other_at_p1));
    apply(
        &mut g.s,
        &g.t,
        &mut g.x,
        &mut Replay,
        Choice(i.expect("either attacker may be blocked")),
    );
    // One creature is left, which has to block, so the next question is what it blocks.
    let aim = g.decide();
    assert_eq!(who(&aim), (DecisionKind::BlockTarget, Seat::P1, Seat::P0));
    assert!(g.s.object(theirs).blocks(other_at_p1));
    let i = (0..2).find(|&i| aim.candidates.object(Choice(i)) == Some(at_p1));
    apply(
        &mut g.s,
        &g.t,
        &mut g.x,
        &mut Replay,
        Choice(i.expect("either attacker may be blocked")),
    );
    // P3's one creature has one attacker to block, and blocks it unasked.
    g.decide();
    assert!(g.s.object(late).blocks(at_p1));
    assert!(g.s.object(p3s).blocks(at_p3));
}

/// Of two players who each choose, the one whose effect began last does, for each player whose
/// blocks they both chose (CR 613.7). An effect of the defending player's own applies only to the
/// others.
#[test]
fn the_last_player_to_say_so_chooses() {
    for (order, p1s, p2s) in [
        ([Seat::P0, Seat::P2], Seat::P2, Seat::P0),
        ([Seat::P2, Seat::P0], Seat::P0, Seat::P0),
    ] {
        for (defender, chooser) in [(Seat::P1, p1s), (Seat::P2, p2s)] {
            let mut g = pod(3);
            let chiefs = [Seat::P0, Seat::P2].map(|owner| (owner, g.put(owner, "Test Chief")));
            let first = g.put(Seat::P0, "Test Bear");
            let second = g.put(Seat::P0, "Test Warden");
            g.put(defender, "Test Bear");
            for player in order {
                let &(_, chief) = chiefs.iter().find(|&&(owner, _)| owner == player).unwrap();
                g.resolve(chief, &COMMAND, None);
            }
            g.attack(&[(first, defender), (second, defender)]);
            let d = blocks_asked(&mut g).expect("what the creature blocks");
            assert_eq!(who(&d), (DecisionKind::BlockTarget, defender, chooser));
        }
    }
}

/// Without the change the defending player chooses, and may choose no blockers.
#[test]
fn a_defending_player_chooses_their_own_blocks_otherwise() {
    let mut g = pod(3);
    g.put(Seat::P0, "Test Chief");
    let bear = g.put(Seat::P0, "Test Bear");
    let theirs = g.put(Seat::P1, "Test Bear");
    g.attack(&[(bear, Seat::P1)]);
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(who(&d), (DecisionKind::Blocker, Seat::P1, Seat::P1));
    assert_eq!(options(&d), [Opt::Done, Opt::Block(theirs)]);
}

/// A creature that attacks a planeswalker is blocked by its controller's creatures and one that
/// attacks a battle by its protector's (CR 802.4a), and once no attacker is left there is nothing
/// for a creature to block.
#[test]
fn a_planeswalker_or_a_battle_is_defended_and_a_removed_attacker_is_not_blocked() {
    for (attacked, removed) in [
        ("Test Walker", false),
        ("Test Battle", false),
        ("Test Walker", true),
    ] {
        let mut g = pod(3);
        let chief = g.put(Seat::P0, "Test Chief");
        let bear = g.put(Seat::P0, "Test Bear");
        let attacked = g.enter(Seat::P2, attacked);
        let theirs = g.put(Seat::P2, "Test Bear");
        g.put(Seat::P1, "Test Bear");
        g.resolve(chief, &COMMAND, None);
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(bear));
        let aim = g.decide();
        g.pick(&aim, Opt::Defender(Some(attacked)));
        g.decide();
        if removed {
            g.s.board().place(bear, Zone::Graveyard).unwrap();
            crate::facade::rederive(&mut g.s, &g.t).unwrap();
        }
        // The Chief's free ability keeps P0 asked for priority in each step.
        loop {
            let d = g.decide();
            assert_eq!(who(&d), (DecisionKind::Priority, Seat::P0, Seat::P0));
            if g.s.turn().step() >= TurnStep::DeclareBlockers {
                break;
            }
            g.pick(&d, Opt::Pass);
        }
        assert_eq!(g.s.object(theirs).is_blocking(), !removed);
    }
}

/// CR 509.1c: a cost to block need not be paid. The other player proposes blocks, and the
/// defending player, whose mana pays for them, may refuse. Fewer are then proposed, until none is
/// left to propose.
#[test]
fn a_defending_player_may_refuse_to_pay_for_the_blocks_chosen() {
    let board = || {
        let mut g = pod(3);
        let chief = g.put(Seat::P0, "Test Chief");
        let usher = g.put(Seat::P0, "Test Usher");
        let blockers = [g.put(Seat::P1, "Test Bear"), g.put(Seat::P1, "Test Raider")];
        let sources = [g.put(Seat::P1, "Test Land"), g.put(Seat::P1, "Test Land")];
        g.resolve(chief, &COMMAND, None);
        g.attack(&[(usher, Seat::P1)]);
        (g, usher, blockers, sources)
    };
    let propose = |g: &mut Pod, blockers: &[Slot]| {
        let mut d = g.pass_until(DecisionKind::Blocker);
        for &blocker in blockers {
            assert_eq!(who(&d), (DecisionKind::Blocker, Seat::P1, Seat::P0));
            assert!(options(&d).contains(&Opt::Done), "nothing must be paid for");
            g.pick(&d, Opt::Block(blocker));
            d = g.decide();
        }
        if d.kind == DecisionKind::Blocker {
            g.pick(&d, Opt::Done);
            d = g.decide();
        }
        assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P1, Seat::P1));
        assert_eq!(d.prompt.cost, ManaCost::generic(blockers.len() as u8));
        d
    };

    let (mut g, usher, [bear, raider], sources) = board();
    let d = propose(&mut g, &[bear, raider]);
    g.pick(&d, Opt::Yes);
    g.decide();
    assert!(g.s.object(bear).blocks(usher) && g.s.object(raider).blocks(usher));
    assert!(sources.iter().all(|&slot| g.s.object(slot).is_tapped()));

    let (mut g, usher, [bear, raider], sources) = board();
    let d = propose(&mut g, &[bear, raider]);
    g.pick(&d, Opt::No);
    assert!(!g.s.object(usher).is_blocked(), "the blocks are taken back");
    let d = propose(&mut g, &[raider]);
    g.pick(&d, Opt::No);
    assert!(blocks_asked(&mut g).is_none(), "nothing is left to propose");
    assert!(!g.s.object(bear).is_blocking() && !g.s.object(raider).is_blocking());
    assert!(sources.iter().all(|&slot| !g.s.object(slot).is_tapped()));
}

/// The question whether to pay is the defending player's: if they leave the game, the declaration
/// goes on without them.
#[test]
fn a_payer_who_leaves_pays_nothing() {
    let mut g = pod(3);
    let chief = g.put(Seat::P0, "Test Chief");
    let usher = g.put(Seat::P0, "Test Usher");
    let bear = g.put(Seat::P1, "Test Bear");
    g.put(Seat::P1, "Test Raider");
    g.put(Seat::P1, "Test Land");
    g.resolve(chief, &COMMAND, None);
    g.attack(&[(usher, Seat::P1)]);
    let d = g.pass_until(DecisionKind::Blocker);
    g.pick(&d, Opt::Block(bear));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert!(matches!(g.s.pending(), Pending::AgreeToBlock { .. }));
    crate::facade::concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let d = g.decide();
    assert_ne!((d.player, d.decider), (Seat::P1, Seat::P1));
    assert!(!matches!(g.s.pending(), Pending::AgreeToBlock { .. }));
}

/// CR 508.5: "defending player" of an attacking creature's ability is the player that creature
/// attacks, the controller of the planeswalker it attacks, even once that planeswalker is gone, or
/// the protector of the battle it attacks.
#[test]
fn a_rule_for_the_defending_player_is_for_the_player_its_creature_attacks() {
    let mut g = pod(4);
    // Its free ability keeps P0 asked for priority once the attack is declared.
    g.put(Seat::P0, "Test Chief");
    let first = g.put(Seat::P0, "Test Warden");
    let second = g.put(Seat::P0, "Test Warden");
    let bear = g.put(Seat::P0, "Test Bear");
    assert_eq!(silenced(&mut g), []);
    g.attack(&[(first, Seat::P1), (second, Seat::P3), (bear, Seat::P2)]);
    assert_eq!(silenced(&mut g), [Seat::P1, Seat::P3]);
    g.s.board().place(first, Zone::Graveyard).unwrap();
    assert_eq!(silenced(&mut g), [Seat::P3]);

    for name in ["Test Walker", "Test Battle"] {
        let mut g = pod(3);
        g.put(Seat::P0, "Test Chief");
        let warden = g.put(Seat::P0, "Test Warden");
        let attacked = g.enter(Seat::P2, name);
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(warden));
        let aim = g.decide();
        g.pick(&aim, Opt::Defender(Some(attacked)));
        g.decide();
        assert_eq!(silenced(&mut g), [Seat::P2], "attacking {name}");
        if name == "Test Walker" {
            g.s.board().place(attacked, Zone::Graveyard).unwrap();
            crate::facade::rederive(&mut g.s, &g.t).unwrap();
            g.decide();
            assert_eq!(silenced(&mut g), [Seat::P2], "the planeswalker is gone");
        }
    }
}

/// A refusal still limits the next blocks proposed after a player with no part in them leaves.
#[test]
fn a_refusal_is_kept_as_another_player_leaves() {
    let mut g = pod(4);
    let chief = g.put(Seat::P0, "Test Chief");
    let usher = g.put(Seat::P0, "Test Usher");
    let bear = g.put(Seat::P1, "Test Bear");
    let raider = g.put(Seat::P1, "Test Raider");
    g.put(Seat::P1, "Test Land");
    g.put(Seat::P1, "Test Land");
    g.resolve(chief, &COMMAND, None);
    g.attack(&[(usher, Seat::P1)]);
    let d = g.pass_until(DecisionKind::Blocker);
    g.pick(&d, Opt::Block(bear));
    let d = g.decide();
    g.pick(&d, Opt::Block(raider));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::YesNo);
    g.pick(&d, Opt::No);
    crate::facade::concede(&mut g.s, &g.t, &mut g.x, Seat::P3);
    let d = g.decide();
    assert_eq!(who(&d), (DecisionKind::Blocker, Seat::P1, Seat::P0));
    g.pick(&d, Opt::Block(raider));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::YesNo, "one creature was the most");
}

/// CR 509.1: refusing to pay for a block takes the declaration back, and the creature may still be
/// chosen to block an attacker that costs nothing. The question names the mana and the life.
#[test]
fn a_creature_whose_costly_block_is_refused_still_blocks_another_for_free() {
    let mut g = pod(3);
    let chief = g.put(Seat::P0, "Test Chief");
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    let faint = g.put(Seat::P1, "Test Faint");
    let land = g.put(Seat::P1, "Test Land");
    g.resolve(chief, &COMMAND, None);
    g.attack(&[(bear, Seat::P1), (raider, Seat::P1)]);
    // The creature must block, since one attacker is free, so only what it blocks is asked.
    let aim = g.pass_until(DecisionKind::BlockTarget);
    let life = g.s.player(Seat::P1).life();
    let i = (0..2).find(|&i| aim.candidates.object(Choice(i)) == Some(bear));
    apply(
        &mut g.s,
        &g.t,
        &mut g.x,
        &mut Replay,
        Choice(i.expect("the strong attacker is offered")),
    );
    let d = g.decide();
    assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P1, Seat::P1));
    assert_eq!(d.prompt.purpose, Purpose::UnlessPays);
    assert_eq!((d.prompt.cost, d.prompt.count), (ManaCost::generic(1), 2));
    g.pick(&d, Opt::No);
    // The one legal declaration left is made without asking.
    g.decide();
    assert!(g.s.object(faint).blocks(raider) && !g.s.object(bear).is_blocked());
    assert!(!g.s.object(land).is_tapped());
    assert_eq!(g.s.player(Seat::P1).life(), life);
}
