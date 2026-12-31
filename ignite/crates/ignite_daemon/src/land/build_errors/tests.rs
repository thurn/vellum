//! Compiler output as rustc and Cargo print it.

use super::*;
use crate::land::comparison::fails_by_regression;

const UNRESOLVED: &str = "\
error[E0433]: failed to resolve: use of undeclared type `Zone`
  --> engine/crates/rules/src/settle.rs:12:9
   |
12 |         Zone::Hand
   |         ^^^^ use of undeclared type `Zone`
   |
help: consider importing this enum
   |
1  + use kernel::Zone;
   |
";
const SUMMARY: &str =
    "error: could not compile `rules` (lib) due to 1 previous error; 2 warnings emitted\n";

fn errors(text: &str) -> Option<BTreeSet<String>> {
    compiler_errors(text, Path::new("/trees/tree-01"))
}

fn at_base(text: &str) -> CheckVerdict {
    CheckVerdict {
        build_failed: true,
        compile_errors: errors(text).unwrap_or_default(),
        outcome: Outcome::Incomplete,
        ..fails_by_regression(&"clippy:rules".parse().unwrap())
    }
}

#[test]
fn an_error_that_moved_down_its_file_is_the_same_error() {
    let moved = UNRESOLVED.replace("12", "140");
    let found = errors(&format!("warning: unused\n\n{moved}\n{SUMMARY}")).unwrap();

    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(blame(&found, Some(&at_base(UNRESOLVED))), Blame::Staging);
}

#[test]
fn the_same_message_at_another_place_is_the_changes_own() {
    for own in [
        UNRESOLVED.replace("settle.rs", "apply.rs"),
        UNRESOLVED.replace("Zone::Hand", "Zone::Library"),
    ] {
        let both = errors(&format!("{UNRESOLVED}\n{own}\n{SUMMARY}")).unwrap();
        let Blame::Change(why) = blame(&both, Some(&at_base(UNRESOLVED))) else {
            panic!("{own} was taken for the error on staging");
        };
        assert!(why.contains("1 compiler errors"), "{why}");
    }
}

#[test]
fn a_repair_of_one_of_two_errors_adds_none() {
    let second = UNRESOLVED.replace("Zone", "Phase");
    let base = at_base(&format!("{UNRESOLVED}\n{second}"));

    assert_eq!(
        blame(&errors(&second).unwrap(), Some(&base)),
        Blame::Staging
    );
}

/// Without every error of both builds, nothing shows that they fail alike.
#[test]
fn a_build_whose_errors_are_not_known_is_blamed_on_the_change() {
    let killed = "error: could not compile `rules` (lib)\n\nCaused by:\n  signal: 9\n";
    assert_eq!(errors(&format!("{UNRESOLVED}\n{killed}")), None);
    let known = errors(UNRESOLVED).unwrap();
    let blamed = |errors: &BTreeSet<String>, base: Option<&CheckVerdict>| {
        matches!(blame(errors, base), Blame::Change(_))
    };

    assert!(blamed(&known, Some(&at_base(killed))));
    assert!(blamed(&BTreeSet::new(), Some(&at_base(UNRESOLVED))));
    assert!(blamed(&BTreeSet::new(), Some(&at_base(killed))));
    assert!(blamed(&known, None));
}

#[test]
fn the_tree_a_build_ran_in_is_no_part_of_its_error() {
    let text = "error: failed to run custom build command for `rules (/trees/tree-01/rules)`\n";
    let found = errors(text).unwrap();
    assert!(found.iter().all(|e| !e.contains("tree-01")), "{found:?}");
}
