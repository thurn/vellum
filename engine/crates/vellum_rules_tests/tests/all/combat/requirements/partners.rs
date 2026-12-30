//! "This creature can't attack unless a black or green creature also attacks."
//! ([`Governed::UnlessAlso`]): a creature that needs another of some kind in the same declaration
//! (see CR 508.1c, CR 508.1d and CR 509.1b). The kind here is a creature with flying.

use super::{
    Ability, CARDS, CardDef, Decklist, Face, Filter, Format, Game, GameTable, Governed, Keywords,
    Objects, Opt, Players, RuleChange, Types, When, check_seeded_boards, options, verify_all_paths,
};
use crate::facade::DecisionKind;
use crate::facade::ids::Slot;

const fn with(filter: Filter) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::UnlessAlso {
            attack: true,
            block: true,
            creatures: Objects::This,
            with: filter,
        },
        when: When::AsUsual,
    }
}

static WITH_A_FLIER: RuleChange = with(Filter::Keywords(Keywords::FLYING));
static WITH_MENACE: RuleChange = with(Filter::Keywords(Keywords::MENACE));

rule_card!(
    pub(super) PUMA,
    "Puma",
    Keywords::NONE,
    &[Ability::rule_change(&WITH_A_FLIER)]
);
// One that is of the kind it needs, so another must be beside it.
rule_card!(
    pub(super) FLYING_PUMA,
    "FlyingPuma",
    Keywords::FLYING,
    &[Ability::rule_change(&WITH_A_FLIER)]
);
// Two kinds at once, one of which it is.
rule_card!(
    pub(super) FUSSY,
    "Fussy",
    Keywords::MENACE,
    &[
        Ability::rule_change(&WITH_A_FLIER),
        Ability::rule_change(&WITH_MENACE),
    ]
);

#[test]
fn creatures_that_need_a_partner_match_the_enumerating_reference() {
    check_seeded_boards(
        &[
            "Vanilla",
            "Vanilla",
            "Vanilla",
            "Flier",
            "Reach",
            "Puma",
            "FlyingPuma",
            "Fussy",
            "Reckless",
            "Reckless",
            "Reckless",
            "Lured",
            "Lured",
            "Menace",
            "Eager",
            "Eager",
        ],
        4,
    );
}

/// The places in `creatures` of the attackers offered once those at the places `declared` are, and
/// whether the player may stop there. `None` if nothing is asked, because one declaration is legal.
fn offered(creatures: &[&'static str], declared: &[usize]) -> Option<(Vec<usize>, bool)> {
    let deck: &Decklist = &[
        (12, "Vanilla"),
        (3, "Puma"),
        (3, "FlyingPuma"),
        (3, "Flier"),
        (3, "Reckless"),
        (3, "ArbiterAtk"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let slots: Vec<Slot> = (creatures.iter())
        .map(|name| g.put(g.attacker, name))
        .collect();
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

/// See CR 508.1c: without a creature of the kind it stays home, and it is no company for itself.
#[test]
fn a_creature_attacks_only_beside_another_of_the_kind_it_needs() {
    assert_eq!(offered(&["Puma", "Vanilla"], &[]), Some((vec![1], true)));
    assert_eq!(offered(&["FlyingPuma"], &[]), None);
    assert_eq!(
        offered(&["FlyingPuma", "Vanilla"], &[]),
        Some((vec![1], true))
    );
    // Either may be declared first, and the declaration can't end with the Puma alone.
    let both = ["Puma", "Flier", "FlyingPuma"];
    let (attackers, done) = offered(&both, &[]).unwrap();
    assert!(attackers.contains(&0) && done);
    let (_, done) = offered(&both, &[0]).unwrap();
    assert!(!done);
    let (attackers, done) = offered(&both, &[1]).unwrap();
    assert!(attackers.contains(&0) && done);
}

/// Two that are of the kind they need are company for each other, and one of them for another that is
/// not of the kind.
#[test]
fn two_creatures_of_the_kind_they_need_attack_together() {
    let pair = ["FlyingPuma", "FlyingPuma", "Vanilla"];
    let (attackers, done) = offered(&pair, &[]).unwrap();
    assert!(attackers.contains(&2) && attackers.iter().any(|&at| at < 2) && done);
    // One Puma counts on the one with flying, which finds none for itself.
    assert_eq!(
        offered(&["FlyingPuma", "Puma", "Vanilla"], &[]),
        Some((vec![2], true))
    );
}

/// See CR 508.1d: a restriction is not overridden by a requirement, so a creature that must attack
/// does so alone where the limit leaves no room for a third.
#[test]
fn a_limit_of_one_attacker_keeps_a_creature_that_needs_another_home() {
    assert_eq!(
        offered(&["Puma", "Flier", "ArbiterAtk"], &[]).map(|(attackers, _)| attackers.contains(&0)),
        Some(false)
    );
}
