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
