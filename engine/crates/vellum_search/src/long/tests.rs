use vellum_card_names::names;
use vellum_engine::{Decklist, Format, GameTable, Large, Outcome, Profile, State};

use super::score::discounted;
use super::*;

/// The candidate visited most leads; of equals, the better mean, not the first.
#[test]
fn equal_visits_go_to_the_better_mean() {
    assert_eq!(leader(&[5, 9, 3], &[4.0, 1.0, 3.0]), 1);
    assert_eq!(leader(&[6, 6, 2], &[1.0, 4.0, 2.0]), 1);
    assert_eq!(leader(&[6, 6], &[3.0, 3.0]), 0);
    assert_eq!(leader(&[0, 0], &[0.0, 0.0]), 0);
}

/// Root stats for [`by_means`] from each tree's `(visits, reward)` per candidate.
fn stats<const N: usize>(trees: &[[(u32, f64); N]]) -> Vec<Vec<Option<(u32, f64)>>> {
    trees
        .iter()
        .map(|t| t.iter().map(|&c| Some(c)).collect())
        .collect()
}

/// Where the vote and the tree-averaged means disagree by more than the noise across trees,
/// the means choose.
#[test]
fn means_overrule_the_vote_past_the_noise() {
    // Candidate 0 has the most visits; 1 leads it by about 0.1 in every tree.
    let trees = stats(&[
        [(100, 50.0), (60, 36.0)],
        [(100, 52.0), (60, 37.2)],
        [(100, 48.0), (60, 34.8)],
        [(100, 51.0), (60, 36.6)],
    ]);
    assert_eq!(leader(&[400, 240], &[201.0, 144.6]), 0);
    assert_eq!(by_means(&trees), 1);
}

/// Where the vote and the means agree, or the lead is within the noise, the vote stands.
#[test]
fn the_vote_stands_where_the_means_agree_or_are_noise() {
    let agree = stats(&[[(100, 60.0), (60, 24.0)], [(100, 62.0), (60, 25.0)]]);
    assert_eq!(by_means(&agree), 0);
    // Candidate 1 leads on average, but one tree says the opposite by as much.
    let noisy = stats(&[
        [(100, 50.0), (60, 42.0)],
        [(100, 50.0), (60, 24.0)],
        [(100, 50.0), (60, 33.0)],
    ]);
    assert_eq!(by_means(&noisy), 0);
    // A lead measured by a single tree has no noise to clear, so it never overrules.
    assert_eq!(by_means(&stats(&[[(100, 50.0), (60, 50.0)]])), 0);
    // Equal visits go to the better mean, as `leader` has it.
    assert_eq!(
        by_means(&stats(&[[(10, 2.0), (10, 8.0)], [(10, 2.0), (10, 8.0)]])),
        1
    );
}

/// A candidate with fewer than a tenth of the leader's visits is never chosen, however
/// good its mean.
#[test]
fn means_never_choose_below_the_visit_floor() {
    let trees = stats(&[
        [(100, 50.0), (4, 4.0), (20, 11.0)],
        [(100, 50.0), (5, 5.0), (20, 11.2)],
        [(100, 50.0), (0, 0.0), (20, 10.8)],
    ]);
    // 1 has the best mean on every tree that tried it, but 9 visits of 300; 2 has 60.
    assert_eq!(by_means(&trees), 2);
    let starved = stats(&[[(100, 50.0), (4, 4.0)], [(100, 50.0), (5, 5.0)]]);
    assert_eq!(by_means(&starved), 0);
}

/// A family reads back as it prints.
#[test]
fn families_round_trip() {
    for s in [
        "pimc18/hidden/rollout/tuned",
        "ismcts18/hands/cut2/estimate",
        "ismcts4/omniscient/eval/estimate",
        "pimc18/omniscient/rollout/tuned/anchor",
        "pimc18/omniscient/rollout/tuned/mid",
        "pimc72/hidden/rollout/tuned/anchor+mid",
        "pimc72/hidden/rollout/tuned/anchor+means",
        "pimc72/hidden/rollout/tuned/means",
        "pimc72/hidden/rollout/tuned/anchor+mid+means",
        "pimc72/hidden/rollout/tuned/anchor+guard",
        "turn72/hidden/rollout/tuned/anchor+guard",
        "turnbudget72/hidden/rollout/tuned/anchor+guard+hold+waste+combat+sure+paired+walker",
        "pimc72/hidden/rollout/tuned/anchor+guard+mid+means",
        "pimc72/hidden/rollout/tuned/anchor+hold",
        "pimc72/hidden/rollout/tuned/anchor+guard+hold+waste+combat",
        "pimc72/hidden/rollout/tuned/anchor+guard+mid+means+hold+waste+combat",
        "pimc72/hidden/rollout/tuned/anchor+expert",
        "pimc72/hidden/rollout/tuned/anchor+order",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure+walker",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure+paired+walker",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure+paired+first+walker",
        "pimc72/hidden/rollout/tuned/prior",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure+paired+first+walker+prior",
        "pimc72/hidden/rollout/tuned/bonus",
        "pimc72/hidden/rollout/tuned/anchor+expert+guard+mid+means+hold+waste+combat+order+sure+paired+first+walker+prior+bonus",
    ] {
        let f: Family = s.parse().unwrap();
        assert_eq!(f.to_string(), s);
    }
    let plain: Family = "pimc18/hidden/rollout/tuned".parse().unwrap();
    assert_eq!(plain.options, Options::default());
    for bad in [
        "pimc0/hidden/rollout/tuned",
        "mcts/hidden/rollout/tuned",
        "pimc1/x/y",
        "pimc18/hidden/rollout/tuned/",
        "pimc18/hidden/rollout/tuned/mid+anchor",
        "pimc18/hidden/rollout/tuned/anchor+anchor",
        "pimc18/hidden/rollout/tuned/deep",
        "pimc18/hidden/rollout/tuned/anchor/mid",
        "pimc18/hidden/rollout/tuned/means+anchor",
        "pimc18/hidden/rollout/tuned/means+means",
        "pimc18/hidden/rollout/tuned/guard",
        "pimc18/hidden/rollout/tuned/guard+mid",
        "pimc18/hidden/rollout/tuned/guard+anchor",
        "pimc18/hidden/rollout/tuned/hold+anchor",
        "pimc18/hidden/rollout/tuned/expert",
        "pimc18/hidden/rollout/tuned/anchor+guard+expert",
        "pimc18/hidden/rollout/tuned/anchor+order+combat",
        "pimc18/hidden/rollout/tuned/order+sure",
        "pimc18/hidden/rollout/tuned/guard+paired",
        "pimc18/hidden/rollout/tuned/paired",
        "pimc18/hidden/rollout/tuned/bonus+prior",
        "pimc18/hidden/rollout/tuned/bonus+bonus",
        "pimc18/hidden/rollout/tuned/anchor+first",
        "pimc18/hidden/rollout/tuned/paired+first",
        "pimc18/hidden/rollout/tuned/anchor+first+paired",
        "pimc18/hidden/rollout/tuned/anchor+sure+order",
        "pimc18/hidden/rollout/tuned/anchor+walker",
        "pimc18/hidden/rollout/tuned/anchor+walker+combat",
        "pimc18/hidden/rollout/tuned/prior+anchor",
    ] {
        assert!(bad.parse::<Family>().is_err(), "{bad}");
    }
}

/// The anchor yields to the search's choice only for a lead past both the margin and the
/// noise across the trees.
#[test]
fn the_anchor_yields_only_to_a_clear_lead() {
    let check = |lead, error, trees| AnchorCheck {
        greedy: Choice(0),
        search: Choice(1),
        lead,
        error,
        trees,
        pairs: None,
    };
    // The Deep Seer incident's Oust on its own token led passing by 0.006.
    assert!(!check(0.006, 0.001, 18).overrides());
    assert!(check(0.05, 0.01, 18).overrides());
    assert!(!check(0.05, 0.03, 18).overrides(), "within the noise");
    assert!(
        check(0.03, 0.5, 1).overrides(),
        "one tree: the margin alone"
    );
    assert!(!check(0.5, 0.0, 0).overrides(), "no tree visited both");
    assert_eq!(check(0.05, 0.01, 18).played(), Choice(1));
    assert_eq!(check(0.006, 0.001, 18).played(), Choice(0));
    let agreed = AnchorCheck {
        search: Choice(0),
        ..check(0.5, 0.0, 18)
    };
    assert_eq!(agreed.played(), Choice(0));
    let (mean, error) = mean_and_error(&[0.1, 0.3]);
    assert!((mean - 0.2).abs() < 1e-12 && (error - 0.1).abs() < 1e-12);
    assert_eq!(mean_and_error(&[0.4]), (0.4, 0.0));
    assert_eq!(mean_and_error(&[]), (0.0, 0.0));
}

#[test]
fn a_paired_anchor_requires_the_margin_and_three_standard_errors() {
    let check = |lead, error, pairs| AnchorCheck {
        greedy: Choice(0),
        search: Choice(1),
        lead,
        error,
        trees: 0,
        pairs: Some(pairs),
    };
    assert!(!check(0.019, 0.0, 20).overrides());
    assert!(!check(0.025, 0.01, 20).overrides());
    assert!(check(0.03, 0.01, 20).overrides());
    assert!(check(ANCHOR_MARGIN, 0.0, 20).overrides());
    assert!(!check(0.5, 0.0, 1).overrides());
}

/// A dealt game of two, whose players the scores are split between.
fn two_players() -> State<Large> {
    let decks: [&Decklist; 2] = [&[(40, names::SWAMP)]; 2];
    let t = GameTable::new(Format::CONSTRUCTED, &vellum_cards::CARDS, decks).unwrap();
    State::deal(&t, 1, Profile::EXACT).unwrap()
}

/// A win scores more the sooner it comes and a loss more the later, a draw even, and an
/// evaluation on the same scale.
#[test]
fn sooner_wins_and_later_losses_score_higher() {
    let end = two_players();
    let value = |outcome, turns| value(outcome, &end, turns, false)[0];
    let (win, loss) = (Outcome::Win(Seat::P0), Outcome::Win(Seat::P1));
    assert!((value(win, 0) - 1.0).abs() < 1e-12 && value(loss, 0).abs() < 1e-12);
    assert!(value(win, 3) > value(win, 8));
    assert!(value(loss, 8) > value(loss, 3));
    assert!(value(win, 40) > 0.5 && value(loss, 40) < 0.5);
    assert!((value(Outcome::Draw, 7) - 0.5).abs() < 1e-12);
    assert!(
        (value(win, 5) + value(loss, 5) - 1.0).abs() < 1e-12,
        "zero-sum"
    );
    let eval = discounted(0.8, 5, false);
    assert!((eval - (0.5 + 0.3 * TURN_DISCOUNT.powi(5))).abs() < 1e-12);
    assert!(eval < value(win, 5));
}

/// With the speed bonus, who wins decides the score and speed only breaks ties: a win
/// scores at least 0.99 and a loss at most 0.01 however late, a sooner win and a later
/// loss still score higher, and a line that plays to a 5% out scores above a certain loss
/// put off longer, which it does not under the full discount.
#[test]
fn the_speed_bonus_is_worth_at_most_a_hundredth_of_a_win() {
    let end = two_players();
    let value = |outcome, turns, bonus| value(outcome, &end, turns, bonus)[0];
    let (win, loss) = (Outcome::Win(Seat::P0), Outcome::Win(Seat::P1));
    for turns in [0, 1, 5, 40, 400, u16::MAX] {
        assert!(value(win, turns, true) >= 0.99, "a win on turn {turns}");
        assert!(value(loss, turns, true) <= 0.01, "a loss on turn {turns}");
    }
    assert!(value(win, 3, true) > value(win, 8, true));
    assert!(value(loss, 8, true) > value(loss, 3, true));
    assert!((value(Outcome::Draw, 7, true) - 0.5).abs() < 1e-12);
    assert!((value(win, 5, true) + value(loss, 5, true) - 1.0).abs() < 1e-12);
    let outs = |bonus| 0.05 * value(win, 10, bonus) + 0.95 * value(loss, 3, bonus);
    assert!(outs(true) > value(loss, 8, true));
    assert!(outs(false) < value(loss, 8, false));
    let eval = discounted(0.8, 5, true);
    assert!(eval > 0.79 && eval < 0.8 && eval > discounted(0.8, 5, false));
}
