use ignite_core::ids::Commit;
use ignite_core::traits::Undone;

use super::lines;

fn undone(path: &str, commit: char, subject: &str) -> Undone {
    Undone {
        path: path.to_owned(),
        commit: Commit::new(commit.to_string().repeat(40)).unwrap(),
        subject: subject.to_owned(),
    }
}

/// The refusal names each commit the landing would undo with its files, and gives the command
/// that takes the tip's version of every file back.
#[test]
fn the_refusal_names_each_undone_commit_and_the_command_that_restores_the_files() {
    let onto = Commit::new("c".repeat(40)).unwrap();
    let out = lines(
        &onto,
        &[
            undone("src/icons.rs", 'a', "fix: show icons"),
            undone("src/pay.rs", 'b', "fix: payability"),
            undone("src/view.rs", 'a', "fix: show icons"),
        ],
    );
    let text: Vec<String> = out
        .iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect();
    assert_eq!(
        text[..3],
        [
            "refused this landing puts 3 files back the way they were before 2 recently landed \
             commits, and its messages do not name them"
                .to_owned(),
            "undoes aaaaaaaaaa fix: show icons: src/icons.rs, src/view.rs".to_owned(),
            "undoes bbbbbbbbbb fix: payability: src/pay.rs".to_owned(),
        ]
    );
    assert!(
        text[3].contains("git checkout cccccccccc -- src/icons.rs src/pay.rs src/view.rs"),
        "{}",
        text[3]
    );
    assert!(text[3].contains("Undoes: <commit>"), "{}", text[3]);
}
