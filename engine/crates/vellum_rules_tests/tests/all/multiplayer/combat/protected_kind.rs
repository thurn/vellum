//! "At the beginning of combat on each opponent's turn, creatures they control can't attack Jaces you
//! control this turn." (`Governed::CantAttackMatchingPlaneswalkers`, CR 508.1c), with other players
//! to attack.

use super::*;
use crate::facade::card::Subtypes;
use crate::facade::reference::verify_all_paths;
use vellum_card::{Subtype, Trigger};

static JACES_PROTECTED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantAttackMatchingPlaneswalkers {
        attackers: Players::ThatPlayer,
        subtype: Subtype::Jace,
    },
    when: When::Never,
};
pub(super) static SENTRY: CardDef = vellum_card::card(
    "Test Sentry",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachOpponent,
        ))
        .effect(&change_rule(&JACES_PROTECTED, Duration::EndOfTurn))])],
);
pub(super) static JACE: CardDef = vellum_card::card(
    "Test Jace",
    &[Face::EMPTY
        .types(Types::PLANESWALKER)
        .subtypes(Subtypes::of(&[Subtype::Jace]))
        .loyalty(4)],
);

const GUARDED: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (1, "Test Walker"),
    (1, "Test Sentry"),
    (2, "Test Jace"),
];

/// P1's Jaces leave the list, one that arrives after the trigger resolved too. P1, their other
/// planeswalker, and P2 with a Jace of their own stay.
#[test]
fn only_the_protected_players_jaces_cant_be_attacked() {
    let mut g = pod_with(GUARDED, 3, Seat::P0);
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    g.put(Seat::P1, "Test Sentry");
    let jace = g.enter(Seat::P1, "Test Jace");
    let walker = g.enter(Seat::P1, "Test Walker");
    let other_jace = g.enter(Seat::P2, "Test Jace");
    let d = g.pass_until(DecisionKind::Attacker);
    let later = g.enter(Seat::P1, "Test Jace");
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    let offered: Vec<Opt<Large>> = g.decide().candidates.options().collect();
    for opt in [
        Opt::AttackPlayer(Seat::P1),
        Opt::AttackPlayer(Seat::P2),
        Opt::Defender(Some(walker)),
        Opt::Defender(Some(other_jace)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert!(!offered.contains(&Opt::Defender(Some(jace))));
    assert!(!offered.contains(&Opt::Defender(Some(later))));
    assert_eq!(offered.len(), 4, "{offered:?}");
}
