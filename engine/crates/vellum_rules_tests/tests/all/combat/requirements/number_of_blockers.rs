//! Requirements to block beside restrictions on how many creatures may block one attacker (see
//! CR 509.1b and CR 509.1c).

use super::*;

#[test]
fn three_blocker_minimum_applies_before_maximizing_requirements() {
    let deck: &Decklist = &[
        (1, "Three"),
        (1, "ThreePrey"),
        (1, "Guard"),
        (12, "Vanilla"),
    ];
    for (name, required) in [("Three", false), ("ThreePrey", true)] {
        for count in [2, 3] {
            let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
            let mut g = Game::with_table(t, 1);
            let attacker = g.put(g.attacker, name);
            g.put(g.defender(), "Guard");
            for _ in 1..count {
                g.put(g.defender(), "Vanilla");
            }
            ask_for_blocks(&mut g, &[attacker]);
            verify_all_paths(&g.s, &g.t);

            let first = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
            if count == 2 {
                assert_eq!(first, [Opt::Done]);
                continue;
            }
            assert_eq!(first.contains(&Opt::Done), !required);
            for placed in 1..=count {
                let blocker = options(&combat::block_decision(&g.s, &g.t, None).unwrap())
                    .into_iter()
                    .find(|opt| matches!(opt, Opt::Block(_)))
                    .expect("a blocker that can complete the group of three");
                combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, blocker).unwrap();
                combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attacker).unwrap();
                let picks = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
                assert_eq!(picks.contains(&Opt::Done), placed == count);
            }
        }
    }
}

#[test]
fn the_one_allowed_blocker_can_choose_another_target_if_it_can_block_again() {
    let deck: &Decklist = &[
        (1, "ArbiterBlk1"),
        (1, "Guard"),
        (1, "Lured"),
        (1, "Reach"),
        (12, "Vanilla"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let lured = g.put(g.attacker, "Lured");
    let plain = g.put(g.attacker, "Vanilla");
    let guard = g.put(g.defender(), "Guard");
    let reach = g.put(g.defender(), "Reach");
    g.put(g.defender(), "ArbiterBlk1");
    ask_for_blocks(&mut g, &[lured, plain]);
    verify_all_paths(&g.s, &g.t);

    for (blocker, can_block_plain) in [(guard, true), (reach, false)] {
        let aim = combat::block_decision(&g.s, &g.t, Some(blocker)).unwrap();
        let Candidates::Objects(targets) = aim.candidates else {
            panic!("expected block targets");
        };
        assert!(targets.contains(lured));
        assert_eq!(targets.contains(plain), can_block_plain);
    }
}
