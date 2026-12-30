//! Rules that count the other creatures of a declaration or name the blockers by a quality: "can't
//! attack unless at least two other creatures attack", "if a creature you control attacks, this
//! creature also attacks if able", "all creatures with flying able to block this creature do so" and
//! "creatures with flying can block only creatures with flying" (see CR 508.1c, CR 508.1d, CR 509.1b
//! and CR 509.1c). Each board is checked against the enumerating reference on every path.

use super::{
    Ability, CARDS, Candidates, CardDef, Decklist, Face, Filter, Format, Game, GameTable, Governed,
    Keywords, Objects, Opt, Players, RuleChange, Types, When, ask_for_blocks, check_seeded_boards,
    combat, options, permanents, verify_all_paths,
};
use crate::facade::DecisionKind;
use crate::facade::ids::Slot;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static NEEDS_TWO: RuleChange = rule(Governed::UnlessOthers {
    attack: true,
    block: true,
    creatures: Objects::This,
    others: 2,
});
static FOLLOWS: RuleChange = rule(Governed::AttacksIfOthersAttack(Objects::This));
static FLIERS_BLOCK_IT: RuleChange = rule(Governed::MustBlockBy {
    attackers: Objects::This,
    blockers: &Filter::Keywords(Keywords::FLYING),
});
static FLIERS_BLOCK_FLIERS: RuleChange = rule(Governed::BlocksOnly {
    blockers: permanents(Filter::Keywords(Keywords::FLYING)),
    attackers: &Filter::Keywords(Keywords::FLYING),
});

rule_card!(
    pub(super) SQUAD,
    "Squad",
    Keywords::NONE,
    &[Ability::rule_change(&NEEDS_TWO)]
);
rule_card!(
    pub(super) FOLLOWER,
    "Follower",
    Keywords::NONE,
    &[Ability::rule_change(&FOLLOWS)]
);
rule_card!(
    pub(super) PIPER,
    "Piper",
    Keywords::NONE,
    &[Ability::rule_change(&FLIERS_BLOCK_IT)]
);
rule_card!(
    pub(super) STORM,
    "Storm",
    Keywords::NONE,
    &[Ability::rule_change(&FLIERS_BLOCK_FLIERS)]
);

#[test]
fn creatures_that_need_two_others_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla", "Squad", "Flier", "Shy", "Reckless", "Lured", "Menace", "Prey", "Eager",
            "Pair",
        ],
        4,
    );
}

#[test]
fn creatures_that_attack_if_others_do_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla", "Follower", "Follower", "Squad", "Shy", "Reckless", "NoAttack", "Herder",
        ],
        4,
    );
}

#[test]
fn blockers_named_by_a_quality_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "Piper",
            "Piper",
            "Flier",
            "Flier",
            "ShyFlier",
            "LuredFlier",
            "Storm",
            "Menace",
            "Lured",
            "Pair",
            "Narrow",
            "Reach",
        ],
        3,
    );
}

fn game(names: &[(u8, &'static str)]) -> Game {
    let mut deck = names.to_vec();
    deck.push((12, "Vanilla"));
    let deck: &Decklist = &deck;
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    Game::with_table(t, 1)
}

/// The places in `creatures` of the attackers offered to a player with them once those at the places
/// `declared` are, and whether the player may stop there. `None` if nothing is asked, because one
/// declaration is legal.
fn offered(
    creatures: &[&'static str],
    declared: &[usize],
    arbiter: bool,
) -> Option<(Vec<usize>, bool)> {
    let mut g = game(&[(3, "Squad"), (3, "Follower"), (1, "ArbiterAtk")]);
    let slots: Vec<Slot> = (creatures.iter())
        .map(|name| g.put(g.attacker, name))
        .collect();
    if arbiter {
        g.put(g.attacker, "ArbiterAtk");
    }
    g.pass_to_combat();
    let mut d = g.decide();
    if d.kind != DecisionKind::Attacker {
        return None;
    }
    verify_all_paths(&g.s, &g.t);
    for &at in declared {
        g.pick(DecisionKind::Attacker, Opt::attack(slots[at]));
        d = g.decide();
    }
    if d.kind != DecisionKind::Attacker {
        return None;
    }
    let offered = options(&d);
    let attackers = (0..slots.len())
        .filter(|&at| offered.contains(&Opt::attack(slots[at])))
        .collect();
    Some((attackers, offered.contains(&Opt::Done)))
}

/// See CR 508.1c: two others must attack beside it, and creatures with the restriction count for each
/// other.
#[test]
fn a_creature_that_needs_two_others_attacks_only_among_three() {
    assert_eq!(
        offered(&["Squad", "Vanilla"], &[], false),
        Some((vec![1], true))
    );
    assert_eq!(offered(&["Squad", "Squad"], &[], false), None);
    let three = ["Squad", "Squad", "Vanilla"];
    assert_eq!(offered(&three, &[], false), Some((vec![0, 2], true)));
    // Once it is declared, two of the three alike must be, which the engine declares unasked. The last
    // may stay home.
    let four = ["Squad", "Vanilla", "Vanilla", "Vanilla"];
    assert_eq!(offered(&four, &[0], false), Some((vec![3], true)));
}

/// See CR 508.1d: the requirement asks nothing until a creature attacks, and the creature may attack
/// by itself.
#[test]
fn a_creature_that_follows_others_may_stay_home_or_attack_alone() {
    let both = ["Follower", "Vanilla"];
    assert_eq!(offered(&both, &[], false), Some((vec![0, 1], true)));
    assert_eq!(offered(&both, &[0], false), Some((vec![1], true)));
    // The Follower is the only answer left, so it is declared unasked.
    let mut g = game(&[(1, "Follower")]);
    let (follower, plain) = (g.put(g.attacker, "Follower"), g.put(g.attacker, "Vanilla"));
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(plain));
    g.finish_combat();
    assert!(g.s.object(follower).is_tapped());
}

/// A restriction is never broken for the requirement: of two creatures only one may attack.
#[test]
fn a_creature_that_follows_others_stays_home_where_one_attacker_is_the_limit() {
    let (_, may_stay_home) = offered(&["Follower", "Vanilla"], &[], true).unwrap();
    assert!(may_stay_home);
}

/// See CR 509.1c: each creature with flying has a requirement for each attacker, so one that can block
/// only one of the two chooses, and a creature without flying is free.
#[test]
fn a_flier_chooses_among_several_attackers_it_must_block() {
    let mut g = game(&[(2, "Piper"), (1, "Flier")]);
    let pipers = [g.put(g.attacker, "Piper"), g.put(g.attacker, "Piper")];
    let plain = g.put(g.attacker, "Vanilla");
    let flier = g.put(g.defender(), "Flier");
    let grounded = g.put(g.defender(), "Vanilla");
    ask_for_blocks(&mut g, &[pipers[0], pipers[1], plain]);
    verify_all_paths(&g.s, &g.t);
    let picks = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    // Neither is done yet, and the creature without flying may block too.
    assert_eq!(picks.len(), 2, "{picks:?}");
    assert!(
        [flier, grounded]
            .iter()
            .all(|&slot| picks.contains(&Opt::Block(slot)))
    );
    let aim = combat::block_decision(&g.s, &g.t, Some(flier)).unwrap();
    let Candidates::Objects(targets) = aim.candidates else {
        panic!("expected block targets");
    };
    assert!(!targets.contains(plain));
    assert!(pipers.iter().any(|&piper| targets.contains(piper)));
}
