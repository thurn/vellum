//! "This creature must be blocked by exactly one creature if able" ([`BlockedBy::ExactlyOneIfAble`]):
//! a requirement that a second blocker breaks (see CR 509.1c), beside requirements that more
//! blockers obey and restrictions that one blocker can't meet.

use super::{
    Ability, CARDS, CardDef, Decklist, Face, Format, Game, GameTable, Keywords, MUST_BLOCK,
    Objects, Opt, RuleChange, Types, ask_for_blocks, check_boards_with_at_most,
    check_seeded_boards, combat, options, verify_all_paths,
};
use vellum_card::BlockedBy;

static BY_EXACTLY_ONE: RuleChange =
    vellum_card::prelude::blocked_by(Objects::This, BlockedBy::ExactlyOneIfAble);

rule_card!(
    pub(super) ONE,
    "One",
    Keywords::NONE,
    &[Ability::rule_change(&BY_EXACTLY_ONE)]
);
rule_card!(
    pub(super) ONE_MENACE,
    "OneMenace",
    Keywords::MENACE,
    &[Ability::rule_change(&BY_EXACTLY_ONE)]
);
rule_card!(
    pub(super) ONE_LURED,
    "OneLured",
    Keywords::NONE,
    &[
        Ability::rule_change(&BY_EXACTLY_ONE),
        Ability::rule_change(&BY_EXACTLY_ONE),
        Ability::rule_change(&MUST_BLOCK),
    ]
);

#[test]
fn exactly_one_blocker_matches_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "One",
            "One",
            "OneMenace",
            "OneLured",
            "Lured",
            "Prey",
            "Narrow",
            "Shy",
            "Eager",
            "NoBlock",
            "NeedsFlier",
            "Flier",
        ],
        4,
    );
}

#[test]
fn blockers_of_two_attackers_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "One",
            "OneMenace",
            "OneLured",
            "Lured",
            "Pair",
            "KeenPair",
            "Narrow",
            "Shy",
        ],
        4,
    );
}

/// The small layout records three attackers for one blocker, so no more
/// attack those that can block any number.
#[test]
fn blockers_of_any_number_match_the_enumerating_reference() {
    check_boards_with_at_most(
        3,
        &[
            "Vanilla",
            "One",
            "OneMenace",
            "OneLured",
            "Lured",
            "Guard",
            "EagerGuard",
            "Prey",
        ],
        3,
    );
}

/// The game in which `attacker` attacks a player with two creatures, who is asked for blocks.
fn attacked_by(attacker: &'static str) -> (Game, crate::facade::ids::Slot) {
    let deck: &Decklist = &[(2, "One"), (2, "OneMenace"), (12, "Vanilla")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let attacker = g.put(g.attacker, attacker);
    g.put(g.defender(), "Vanilla");
    g.put(g.defender(), "Vanilla");
    ask_for_blocks(&mut g, &[attacker]);
    verify_all_paths(&g.s, &g.t);
    (g, attacker)
}

/// Declares the first creature offered as a blocker of `attacker`, and gives what is offered then.
fn block_once(
    g: &mut Game,
    attacker: crate::facade::ids::Slot,
) -> Vec<Opt<vellum_kernel::layout::Small>> {
    let blocker = options(&combat::block_decision(&g.s, &g.t, None).unwrap())
        .into_iter()
        .find(|opt| matches!(opt, Opt::Block(_)))
        .expect("a creature that can block");
    combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, blocker).unwrap();
    combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attacker).unwrap();
    verify_all_paths(&g.s, &g.t);
    options(&combat::block_decision(&g.s, &g.t, None).unwrap())
}

#[test]
fn one_creature_must_block_and_a_second_may_not() {
    let (mut g, attacker) = attacked_by("One");
    let first = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert!(!first.contains(&Opt::Done), "one creature has to block");
    assert_eq!(block_once(&mut g, attacker), [Opt::Done]);
}

/// The requirement can't be obeyed while two or more creatures have to block together, so "the
/// defending player may block it with multiple creatures or may leave it unblocked", as the ruling
/// on Nacatl War-Pride says.
#[test]
fn an_attacker_with_menace_may_be_blocked_by_two_or_by_none() {
    let (mut g, attacker) = attacked_by("OneMenace");
    let first = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert!(first.contains(&Opt::Done), "nothing has to block");
    let second = block_once(&mut g, attacker);
    assert!(
        !second.contains(&Opt::Done),
        "one creature can't block alone"
    );
    assert_eq!(block_once(&mut g, attacker), [Opt::Done]);
}

/// Nacatl War-Pride attacks with a copy of itself for each creature that could block, and one more.
/// The search must see at once that no declaration blocks them all, rather than try every set of
/// attackers to leave unblocked.
#[test]
fn many_attackers_that_want_one_blocker_are_solved_quickly() {
    const BLOCKERS: usize = 20;
    let deck: &Decklist = &[(21, "One"), (20, "Vanilla")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let attackers: Vec<_> = (0..=BLOCKERS).map(|_| g.put(g.attacker, "One")).collect();
    for _ in 0..BLOCKERS {
        g.put(g.defender(), "Vanilla");
    }
    ask_for_blocks(&mut g, &attackers);
    let picks = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert!(!picks.contains(&Opt::Done), "every creature has to block");
}
