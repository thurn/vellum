//! A creature of their own and another player's that each player chooses in secret, and what a player
//! who chooses how everyone votes learns of a secret choice.

use super::*;

/// A secret choice that is no vote is each player's own, though another player chooses how everyone
/// votes this turn (see CR 701.38a). Its answers stay secret in the same way.
#[test]
fn a_player_who_chooses_votes_does_not_learn_a_secret_choice() {
    let mut ambush = None;
    let mut g = Table::asking_among(Seat::P2, PUPPETEER.name, &[], |t, s| {
        bears(t, s, Seat::P2, 3);
        let library = s.zone(ZoneKey::Of(Seat::P0, Zone::Library));
        ambush =
            crate::fixture_slots(library).find(|&slot| s.definition_name(t, slot) == AMBUSH.name);
        s.board().place(ambush.unwrap(), Zone::Battlefield).unwrap();
    });
    assert_eq!(g.s.chooser_of_votes(&g.t), Some(Seat::P0));
    // P2's turn goes on, with no attack, until P0 has priority.
    while g.decide().player != Seat::P0 {
        let attacks = g.decide().kind == DecisionKind::Attacker;
        g.pick(if attacks { Opt::Done } else { Opt::Pass });
    }
    g.pick(Opt::Activate {
        slot: ambush.unwrap(),
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Player(Seat::P2));
    while g.decide().candidates.option(Choice(0)) == Some(Opt::Pass) {
        g.pick(Opt::Pass);
    }
    assert_eq!(g.decide().player, Seat::P2);
    g.choose(1);
    assert_eq!(g.decide().player, Seat::P0);
    let known =
        |viewer| -> Vec<usize> { g.dealt_answers(viewer).iter().map(BTreeSet::len).collect() };
    assert_eq!((known(Seat::P0), known(Seat::P2)), (vec![3], vec![1]));
}

/// CR 101.4, CR 608.2d: each player in turn order from the active player chooses a creature of their
/// own and then another player's. Each earlier choice is redrawn, among as many creatures as it had,
/// for everyone but the player who made it, and every creature chosen is destroyed.
#[test]
fn each_players_two_creatures_stay_secret_until_all_have_chosen() {
    let order = [Seat::P1, Seat::P2, Seat::P0];
    let mut g = Table::asking_among(Seat::P1, CALL.name, &[], |t, s| {
        for (player, n) in [(Seat::P0, 2), (Seat::P1, 3), (Seat::P2, 1)] {
            bears(t, s, player, n);
        }
    });
    // P2's one creature is chosen without asking, so P2 answers one question.
    let asked = [
        (Seat::P1, true, 3),
        (Seat::P1, false, 3),
        (Seat::P2, false, 5),
        (Seat::P0, true, 2),
        (Seat::P0, false, 4),
    ];
    let lone = (g.s.battlefield().iter().copied()).find(|&slot| {
        g.s.controller(slot) == Seat::P2 && g.s.definition_name(&g.t, slot) == BEAR.name
    });
    let mut chosen: BTreeSet<_> = lone.into_iter().collect();
    for (place, &(player, own, among)) in asked.iter().enumerate() {
        let d = g.decide();
        assert_eq!((d.prompt.purpose, d.player), (Purpose::Choose, player));
        assert_eq!((d.kind, d.len()), (DecisionKind::ChooseObject, among));
        for slot in (0..among).filter_map(|i| d.candidates.object(Choice::at(i))) {
            assert_eq!(g.s.controller(slot) == player, own, "{d:?}");
        }
        for viewer in order {
            let answers = g.dealt_answers(viewer);
            for (seen, &(chooser, _, among)) in answers.iter().zip(&asked[..place]) {
                let known = if viewer == chooser { 1 } else { among };
                assert_eq!(seen.len(), known, "{chooser:?}'s choice as {viewer:?}");
            }
        }
        let told =
            (g.x.events.drain()).any(|event| matches!(event, Event::PermanentAffected { .. }));
        assert!(!told, "nothing is revealed before all have chosen");
        chosen.extend(d.candidates.object(Choice::at(place % 2)));
        g.choose(place % 2);
    }
    let left: u64 = order.map(|player| g.bears_of(player)).iter().sum();
    assert_eq!(left, 6 - chosen.len() as u64);
    assert!(
        chosen
            .iter()
            .all(|&slot| !g.s.object(slot).on_battlefield())
    );
}

/// Two players may choose different tokens of one stack, which has one controller.
#[test]
fn a_secret_pair_takes_two_identical_tokens() {
    for (places, left) in [([0, 0], 4), ([0, 1], 3)] {
        let mut g = Table::asking_among(Seat::P0, CALL.name, &[], |t, s| {
            crate::mana_stacks::token_stack(t, s, Seat::P1, &BEAR, 5);
        });
        for (chooser, place) in [(Seat::P0, places[0]), (Seat::P1, places[1])] {
            let d = g.decide();
            assert_eq!((d.player, d.len()), (chooser, 3), "{d:?}");
            for viewer in [Seat::P0, Seat::P1, Seat::P2] {
                for seen in g.dealt_answers(viewer) {
                    assert_eq!(seen.len(), if viewer == Seat::P0 { 1 } else { 3 });
                }
            }
            g.choose(place);
        }
        let d = g.decide();
        assert_eq!((d.player, d.len()), (Seat::P2, 3));
        g.choose(0);
        assert_eq!(g.bears_of(Seat::P1), left, "{places:?}");
    }
}
