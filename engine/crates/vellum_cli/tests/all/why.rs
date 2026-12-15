use vellum_cli::blunders::{entries, reach, run_seed};
use vellum_cli::transcript::labels;
use vellum_engine::{Choice, Scratch, observe};
use vellum_search::{Agent, AgentDecision, Family, LongSearch, Settings};

use crate::common::TEST;
use vellum_cli::why::*;

fn oust(a: &str, b: &str) -> Result<String, String> {
    run(
        &TEST,
        &["oust-own-token", "--a", a, "--b", b, "--rollouts", "8"].map(str::to_owned),
    )
}

#[test]
fn identical_choices_have_identical_rollouts() {
    let out = oust("pass", "pass").unwrap();
    assert!(
        out.contains("A - B  +0.00 pp    paired SE  0.00 pp"),
        "{out}"
    );
    assert!(out.contains("Choice\n\nA won, B lost"), "{out}");
    assert_eq!(out.matches("No such pairs.").count(), 2, "{out}");
    let score = out.split_once("Search score\nA  ").unwrap().1;
    let (a, rest) = score.split_once("    B  ").unwrap();
    let (b, rest) = rest.split_once("    A - B  ").unwrap();
    assert_eq!(a, b);
    assert!(rest.starts_with("+0.0000    paired SE  0.0000"));
}

#[test]
fn compares_oust_and_pass() {
    let out = oust("cast Oust", "pass").unwrap();
    assert!(out.contains("\nWin rate\n"));
    assert!(out.contains("Target          Rogue Token (P1)"), "{out}");
    assert!(out.contains("\nA won, B lost\n"));
    assert!(out.contains("\nB won, A lost\n"));
}

#[test]
fn an_unknown_choice_lists_candidates() {
    let err = oust("missing", "pass").unwrap_err();
    assert!(err.contains("unknown choice \"missing\""));
    assert!(err.contains("cast Oust"));
    assert!(err.contains("pass"));
}

#[test]
fn prints_both_tree_branches() {
    let out = run(
        &TEST,
        &[
            "oust-own-token",
            "--a",
            "cast Oust",
            "--b",
            "pass",
            "--rollouts",
            "1",
            "--family",
            "turnbudget72/hidden/rollout/tuned",
            "--tree",
            "--work",
            "100k",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    let tree = out.split_once("\nTree (100000 steps").unwrap().1;
    assert!(tree.contains("\nTurn search used "), "{tree}");
    for prefix in ["A \"cast Oust\"  ", "B \"pass\"  "] {
        let (visits, mean) = tree
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .and_then(|stats| stats.split_once(" visits, mean "))
            .unwrap_or_else(|| panic!("missing statistics for {prefix:?} in {tree}"));
        let visits = visits.parse::<u64>().expect("a visit count");
        if visits == 0 {
            assert_eq!(mean, "-", "{tree}");
        } else {
            assert!(mean.parse::<f64>().is_ok_and(f64::is_finite), "{tree}");
        }
    }
}

#[test]
fn tree_report_counts_the_ordinary_search_visits() {
    let name = "oust-own-token";
    let entry = entries()
        .unwrap()
        .into_iter()
        .find(|entry| entry.name == name)
        .unwrap();
    let at = reach(&TEST, &entry).unwrap();
    let mut scratch = Scratch::new();
    let obs = observe(&at.s, &at.t, &mut scratch, at.d.decider);
    let candidates = labels(&at.t, &at.s, &at.d);
    let mut choices = ["cast Oust", "pass"]
        .map(|name| Choice(candidates.iter().position(|label| label == name).unwrap() as u16));
    // Ask for the roots in reverse order so a report indexed by candidate order fails.
    choices.sort_unstable_by_key(|choice| std::cmp::Reverse(choice.index()));
    for family in [
        "pimc8/hidden/rollout/tuned",
        "ismcts4/hidden/rollout/tuned",
        "turnbudget72/hidden/rollout/tuned",
    ] {
        let settings = Settings {
            family: family.parse::<Family>().unwrap(),
            work: 100_000,
            threads: 2,
            miniature: None,
        };
        let seed = run_seed(name, 0);
        let mut ordinary = LongSearch::new(&at.t, settings, seed);
        let mut traced = LongSearch::new(&at.t, settings, seed);
        let report = traced.choose_with_tree(obs, &at.d, choices, labels);
        assert_eq!(
            report.choice,
            ordinary.choose(obs, &at.d, AgentDecision(0)),
            "{family}"
        );
        let search = ordinary.last_search().unwrap();
        for (branch, choice) in report.branches.into_iter().zip(choices) {
            let i = usize::from(choice.index());
            let mut parent = branch.visits.count;
            assert_eq!(parent, u64::from(search.visits[i]), "{family} choice {i}");
            if let Some(mean) = branch.visits.mean() {
                let expected = search.rewards[i] / f64::from(search.visits[i]);
                assert!((mean - expected).abs() < 1e-12, "{family}");
            } else {
                assert_eq!(search.visits[i], 0, "{family}");
            }
            // The report only shows decisions the search actually traced below this move.
            for level in branch.levels {
                let children = level.decisions.iter().flat_map(|d| &d.children);
                assert!(children.map(|(_, visits)| visits.count).sum::<u64>() <= parent);
                parent = level.follow.map_or(0, |(group, child)| {
                    level.decisions[group].children[child].1.count
                });
            }
        }
    }
}
