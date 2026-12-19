use super::*;

const NOTES: &str = "\
Next theme: 1. Types (two rounds ran in parallel)
bugs.md reviewed through: aaaa111
Bug reports reviewed through: 2026-12-19T14:00:00Z

Recent rounds:
- Theme 4: older work (r4).
- Theme 3: old work (r3).

Candidates:
1. Types:
- an old type candidate
2. Modules:
- a module candidate
  with a second line
";

fn result(notes: &str) -> RoundResult {
    RoundResult::parse(notes).unwrap()
}

#[test]
fn a_round_replaces_its_theme_and_cursors_and_moves_the_next_theme_on() {
    let base = Base::read(NOTES, Seq(3), 1);
    let ours = result(
        "Round: newtype for ids (abc123).\n\
         bugs.md reviewed through: bbbb222\n\
         Candidates:\n\
         - a new type candidate\n",
    );
    let merged = merge(NOTES, &base, 1, &ours).unwrap();
    assert_eq!(merged.next_theme, Some(2));
    assert!(merged.kept_cursors.is_empty());
    assert_eq!(
        merged.notes,
        "\
Next theme: 2. Modules
bugs.md reviewed through: bbbb222
Bug reports reviewed through: 2026-12-19T14:00:00Z

Recent rounds:
- Theme 1: newtype for ids (abc123).
- Theme 4: older work (r4).
- Theme 3: old work (r3).

Candidates:
1. Types:
- a new type candidate
2. Modules:
- a module candidate
  with a second line
"
    );
}

/// Two rounds of different themes read the same notes. The second to apply keeps the first's
/// theme, round line and cursor, and moves the next theme on from where the first left it.
#[test]
fn a_sibling_rounds_theme_and_cursor_survive_a_later_apply() {
    let first_base = Base::read(NOTES, Seq(3), 1);
    let second_base = Base::read(NOTES, Seq(3), 2);
    let first = result(
        "Round: first.\n\
         bugs.md reviewed through: bbbb222\n\
         Bug reports reviewed through: 2026-12-19T15:00:00Z\n\
         Candidates:\n- first's candidate\n",
    );
    let after_first = merge(NOTES, &first_base, 1, &first).unwrap().notes;

    let second = result(
        "Round: second.\n\
         bugs.md reviewed through: cccc333\n\
         Bug reports reviewed through: 2026-12-19T16:00:00Z\n\
         Candidates:\n- second's candidate\n",
    );
    let merged = merge(&after_first, &second_base, 2, &second).unwrap();
    let notes = merged.notes;
    assert!(notes.contains("1. Types:\n- first's candidate\n2. Modules:\n- second's candidate"));
    assert!(notes.contains("Recent rounds:\n- Theme 2: second.\n- Theme 1: first.\n"));
    // The first round moved the cursor after the second read it: its commit stays, and the
    // later bug report time wins.
    assert!(
        notes.contains("bugs.md reviewed through: bbbb222"),
        "{notes}"
    );
    assert!(notes.contains("Bug reports reviewed through: 2026-12-19T16:00:00Z"));
    assert_eq!(merged.kept_cursors, ["Bug reports", "bugs.md"]);
    assert_eq!(merged.next_theme, Some(1));
    assert!(notes.starts_with("Next theme: 1. Types\n"));

    // A round whose theme is not the one named next leaves it, since a sibling moved it.
    let late = merge(&notes, &Base::read(&notes, Seq(5), 2), 2, &second).unwrap();
    assert_eq!(late.next_theme, None);
    assert!(late.notes.starts_with("Next theme: 1. Types\n"));
}

#[test]
fn a_round_of_the_same_theme_after_another_is_refused() {
    let base = Base::read(NOTES, Seq(3), 1);
    let first = result("Round: first.\nCandidates:\n- first's\n");
    let after = merge(NOTES, &base, 1, &first).unwrap().notes;
    let second = result("Round: second.\nCandidates:\n- second's\n");
    assert_eq!(
        merge(&after, &base, 1, &second),
        Err(MergeError::ThemeChanged(1))
    );
    assert_eq!(merge(NOTES, &base, 9, &second), Err(MergeError::NoTheme(9)));
}

#[test]
fn results_keep_five_candidates_and_the_notes_keep_eight_rounds() {
    let many = (1..=7).fold(String::new(), |all, n| {
        all + &format!("- c{n}\n  more {n}\n")
    });
    let ours = result(&format!("Round: r.\nCandidates:\n{many}"));
    assert_eq!(ours.candidates.len(), 10);
    assert_eq!(ours.candidates.last().unwrap(), "  more 5");

    let rounds = (1..=8).fold(String::new(), |all, n| all + &format!("- Theme 1: r{n}.\n"));
    let notes =
        format!("Next theme: 1. Types\n\nRecent rounds:\n{rounds}\nCandidates:\n1. Types:\n");
    let merged = merge(&notes, &Base::read(&notes, Seq(1), 1), 1, &ours).unwrap();
    assert!(merged.notes.contains("- Theme 1: r.\n"));
    assert!(merged.notes.contains("- Theme 1: r7.\n"));
    assert!(!merged.notes.contains("r8."), "{}", merged.notes);
    // One theme: the next round takes it again.
    assert_eq!(merged.next_theme, Some(1));
}

#[test]
fn notes_without_a_round_line_are_no_result() {
    assert!(RoundResult::parse("Candidates:\n- x\n").is_err());
    assert_eq!(next_theme(NOTES), Some(1));
    assert_eq!(
        report_cursor(NOTES),
        Some("2026-12-19T14:00:00Z".parse().unwrap())
    );
}
