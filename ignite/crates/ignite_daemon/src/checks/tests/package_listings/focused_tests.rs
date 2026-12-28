//! Focused test commands in a tree with no whole-family listing.

use super::*;
use crate::checks::verbs::TestVerb;

#[test]
fn focused_filters_share_preparation_until_build_inputs_change() {
    let manifest = SCOPED.replacen(
        r#"inputs = ["crate-closure"]"#,
        r#"inputs = ["crate-closure", "game/ui/src/lib.rs"]"#,
        1,
    );
    let packages = &["core", "cards", "ui"];
    let (world, mut ctx, _, _, compiler) =
        staged_builds::workspace_with_packages(&manifest, packages);
    // The public test verb gets a fresh check runner on each call, as cloud workers can.
    let open = || {
        daemon(
            &world,
            ignite_store::local::open(&world.dir.join("local.db")).unwrap(),
            staged_builds::workspace_trees_packages(&world, packages),
        )
    };
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    ctx.launcher = world.launcher.clone();

    let run = |package: &str, case: &str, whole_workspace: bool| {
        *world.launcher.listing.lock().unwrap() = listing(package, whole_workspace);
        *world.launcher.nextest_run.lock().unwrap() =
            serde_json::json!({"type": "test", "event": "ok", "name": format!("{package}::{package}${case}")})
                .to_string();
        let check = format!("rs:{package}::{case}");
        let verb = TestVerb {
            checks: open(),
            express: None,
        };
        let reply = verb.run(&ctx, &named::test_request(&world, &[&check]));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let json = reply.json.unwrap();
        assert_eq!(json["outcomes"].as_array().unwrap().len(), 1, "{json}");
        assert_eq!(json["outcomes"][0]["check"], check);
        let commands = world.launcher.commands("cargo");
        let command = commands.last().unwrap();
        let selection = if whole_workspace {
            vec!["--workspace"]
        } else {
            vec!["-p", package]
        };
        assert_eq!(&command[1..3], ["nextest", "run"], "{check}: {commands:?}");
        assert_eq!(&command[3..3 + selection.len()], selection.as_slice());
        assert_eq!(
            &command[command.len() - 2..],
            ["-E", &format!("(binary_id(={package}) & test(={case}))")]
        );
    };
    let counts = || {
        (
            compiler.builds.lock().unwrap().len(),
            list_commands(&world).len(),
        )
    };

    run("cards", "b1", false);
    assert_eq!(counts(), (1, 1));
    run("core", "a1", false);
    assert_eq!(counts(), (2, 2));
    run("cards", "b2", false);
    assert_eq!(counts(), (2, 2), "the new filter needs no Cargo listing");
    assert!(open().latest_listing("rs").is_none());

    change_file(
        &world,
        "game/ui/src/lib.rs",
        Some("game/ui"),
        "pub fn changed() {}",
        'd',
    );
    run("cards", "b3", false);
    assert_eq!(counts(), (3, 3));

    change_file(
        &world,
        "game/cards/Cargo.toml",
        Some("game/cards"),
        "[features]\nextra = []\n",
        'e',
    );
    compiler
        .solo_feature
        .lock()
        .unwrap()
        .insert("cards".into(), "extra".into());
    run("cards", "b4", true);
    assert_eq!(counts(), (4, 4));
    assert!(compiler.builds.lock().unwrap()[3].contains(&"--workspace".to_owned()));
}

fn listing(package: &str, whole_workspace: bool) -> String {
    let testcases = |names: &[&str]| {
        names
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    serde_json::json!({"ignored": false, "filter-match": {"status": "matches"}}),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    let mut suites = BTreeMap::new();
    for (member, cases) in [
        ("cards", &["b1", "b2", "b3", "b4"][..]),
        ("core", &["a1"][..]),
    ] {
        if whole_workspace || member == package {
            suites.insert(
                member,
                serde_json::json!({
                    "binary-id": member, "binary-name": member, "package-name": member,
                    "testcases": testcases(cases),
                }),
            );
        }
    }
    serde_json::json!({"rust-suites": suites}).to_string()
}
