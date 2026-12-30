//! "This creature must be blocked by two or more creatures if able" ([`BlockedBy::AtLeastIfAble`]): a
//! requirement that several blockers obey together (see CR 509.1c), beside "must be blocked if able",
//! which the first of them obeys, and restrictions on how many may block.

use super::{
    Ability, CARDS, CardDef, Decklist, Face, Format, Game, GameTable, Keywords, MUST_BE_BLOCKED,
    MUST_BLOCK, Objects, Opt, RuleChange, Types, ask_for_blocks, check_boards_with_at_most,
    check_seeded_boards, combat, options, verify_all_paths,
};
use crate::facade::ids::Slot;
use vellum_card::BlockedBy;

static BY_TWO: RuleChange =
    vellum_card::prelude::blocked_by(Objects::This, BlockedBy::AtLeastIfAble(2));
static BY_THREE: RuleChange =
    vellum_card::prelude::blocked_by(Objects::This, BlockedBy::AtLeastIfAble(3));

rule_card!(
    pub(super) HUGE,
    "Huge",
    Keywords::NONE,
    &[
        Ability::rule_change(&MUST_BE_BLOCKED),
        Ability::rule_change(&BY_TWO),
    ]
);
rule_card!(
    pub(super) HUGE_MENACE,
    "HugeMenace",
    Keywords::MENACE,
    &[Ability::rule_change(&BY_TWO)]
);
rule_card!(
    pub(super) HUGE_LURED,
    "HugeLured",
    Keywords::NONE,
    &[
        Ability::rule_change(&BY_THREE),
        Ability::rule_change(&MUST_BLOCK),
    ]
);
// Two requirements of one number and one of another, with nothing for the first blocker.
rule_card!(
    pub(super) HUGER,
    "Huger",
    Keywords::NONE,
    &[
        Ability::rule_change(&BY_THREE),
        Ability::rule_change(&BY_TWO),
        Ability::rule_change(&BY_THREE),
    ]
);

#[test]
fn several_blockers_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "Huge",
            "Huge",
            "HugeMenace",
            "HugeLured",
            "Huger",
            "One",
            "Lured",
            "Prey",
            "Menace",
            "Narrow",
            "Shy",
            "Eager",
            "NoBlock",
        ],
        4,
    );
}

#[test]
fn several_blockers_of_two_attackers_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "Huge",
            "HugeMenace",
            "HugeLured",
            "Huger",
            "One",
            "Pair",
            "KeenPair",
            "Narrow",
            "Shy",
        ],
        4,
    );
}

/// The small layout records three attackers for one blocker, so no more attack those that can block
/// any number.
#[test]
fn several_blockers_of_any_number_match_the_enumerating_reference() {
    check_boards_with_at_most(
        3,
        &[
            "Vanilla",
            "Huge",
            "HugeMenace",
            "Huger",
            "OneMenace",
            "Guard",
            "EagerGuard",
            "Prey",
        ],
        3,
    );
}

/// The game in which `attackers` attack a player with `blockers` creatures, who is asked for blocks.
fn attacked_by(attackers: &[&'static str], blockers: usize) -> (Game, Vec<Slot>) {
    let deck: &Decklist = &[(21, "Huge"), (2, "Menace"), (20, "Vanilla"), (21, "Huger")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let attackers: Vec<_> = (attackers.iter())
        .map(|&name| g.put(g.attacker, name))
        .collect();
    for _ in 0..blockers {
        g.put(g.defender(), "Vanilla");
    }
    ask_for_blocks(&mut g, &attackers);
    (g, attackers)
}

fn picks(g: &Game) -> Vec<Opt<vellum_kernel::layout::Small>> {
    options(&combat::block_decision(&g.s, &g.t, None).unwrap())
}

/// Declares the first creature offered as a blocker of `attacker`.
fn block_once(g: &mut Game, attacker: Slot) {
    let blocker = (picks(g).into_iter())
        .find(|opt| matches!(opt, Opt::Block(_)))
        .expect("a creature that can block");
    combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, blocker).unwrap();
    combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attacker).unwrap();
    verify_all_paths(&g.s, &g.t);
}

/// "If only one creature can block Gorm the Great, that creature does so", and a third creature has
/// a choice.
#[test]
fn as_many_creatures_as_can_have_to_block_up_to_two() {
    for (blockers, forced) in [(1, 1), (2, 2), (3, 2)] {
        let (mut g, attackers) = attacked_by(&["Huge"], blockers);
        for already in 0..forced {
            assert!(
                !picks(&g).contains(&Opt::Done),
                "{already} of {blockers} block"
            );
            block_once(&mut g, attackers[0]);
        }
        assert!(
            picks(&g).contains(&Opt::Done),
            "{forced} of {blockers} block"
        );
        assert_eq!(picks(&g).len(), 1 + blockers - forced);
    }
}

/// Two creatures can both block the attacker with menace and break two requirements, so they block
/// the other one.
#[test]
fn a_creature_with_menace_beside_it_goes_unblocked() {
    let (mut g, attackers) = attacked_by(&["Huge", "Menace"], 2);
    for _ in 0..2 {
        let Opt::Block(blocker) = picks(&g)[0] else {
            panic!("a creature has to block: {:?}", picks(&g));
        };
        combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, Opt::Block(blocker)).unwrap();
        let targets = combat::block_decision(&g.s, &g.t, Some(blocker)).unwrap();
        assert_eq!(targets.candidates.len(), 1);
        assert_eq!(
            targets.candidates.object(crate::facade::Choice(0)),
            Some(attackers[0])
        );
        combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attackers[0]).unwrap();
    }
    assert_eq!(picks(&g), [Opt::Done]);
}

/// The search must see at once that no declaration obeys more than one requirement for each block,
/// or for each two, rather than try every way to share out the blockers.
#[test]
fn many_attackers_that_want_several_blockers_are_solved_quickly() {
    for name in ["Huge", "Huger"] {
        let (g, _) = attacked_by(&[name; 21], 20);
        assert!(
            !picks(&g).contains(&Opt::Done),
            "every creature has to block"
        );
    }
}
