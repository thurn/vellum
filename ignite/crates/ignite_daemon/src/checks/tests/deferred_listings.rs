//! A landing gate that prices builds (`gate.zero_extra_builds`) builds only the products it
//! planned to build. A family whose listing needs any other product is left to tip
//! verification, even when the gate finds out only while listing it.

use super::dependents::{MANIFEST, land, workspace};
use super::*;
use ignite_core::protocol::Usage;
use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::BuildResult;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    }
}

fn family(name: &str, needs: &str, always: bool) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = {always}\nneeds = [{needs}]\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n"
    )
}

/// `deps` reads only `lib`, which the change leaves alone.
const DEPS: &str =
    "[product.deps]\nbuild = \"make deps\"\ninputs = [\"lib\"]\noutputs = [\"out\"]\n";

/// On 2026-12-17 three landings of a change to the client's files failed with a product's
/// "BUILD ... failed" and "the inputs of ... changed during the gate", though nothing the
/// product reads had changed, and stopped with "1 family not listed". The gate
/// had counted the product as current when it priced the landing, so it listed the family
/// that needed it, and the product was no longer current when the listing asked for it. The
/// meter, which builds nothing it did not plan to, refused the build, and the gate read the
/// refusal as a fault. A family whose listing meets such a refusal is now left to tip
/// verification, as if it had been cold from the start.
#[test]
fn a_listing_the_gate_will_not_build_for_is_left_to_tip_verification() {
    let manifest = [
        DEPS.to_owned(),
        family("transport", "\"deps\"", false),
        family("zlint", "", true),
    ]
    .join("\n");
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"transport:a\"}\n{\"check\": \"zlint:ok\"}\n".to_owned();
    // `deps` is current when the gate prices the landing, and stops being current while the
    // fast pre-pass runs `zlint`, before `transport` is listed.
    world.builds.script(&tree(), "deps", BuildResult::Current);
    let builds = world.builds.clone();
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        builds.script(
            &tree(),
            "deps",
            BuildResult::Failed {
                output: PathBuf::from("never-read"),
                usage: Usage::default(),
            },
        );
    }));

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(gated.run.passed(), "{gated:?}");
    assert!(world.builds.requests().is_empty(), "nothing was built");
    assert!(gated.run.build_failures.is_empty(), "{gated:?}");
    assert!(gated.run.unlisted.is_empty(), "{gated:?}");
    assert_eq!(gated.run.cold_families, ["transport"]);
    assert_eq!(gated.run.outcomes, [(name("zlint:ok"), Outcome::Pass)]);
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(!text.contains("changed during the gate"), "{text}");
    assert!(
        text.contains("1 family not listed, as listing needs"),
        "{text}"
    );
    assert!(text.contains("deferred products deps"), "{text}");
}

/// `doc` is held for the next stage, and `zlint` is in the always set.
fn held_world(changed: &[&str], listed_before: &str) -> World {
    let manifest = [
        format!("{}stage = \"candidate\"\n", family("doc", "", false)),
        family("zlint", "", true),
    ]
    .join("\n");
    let mut world = world(&manifest, changed, FakeHistory::default());
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"doc:a\"}\n{\"check\": \"zlint:ok\"}\n".to_owned();
    let kept = serde_json::from_str(&format!(
        "{{\"sources\": \"{}\", \"checks\": [{{\"check\": \"{listed_before}\"}}]}}",
        "0".repeat(64)
    ))
    .unwrap();
    world.checks.keep_names("doc", &kept);
    world
}

fn lists(world: &World) -> usize {
    world.launcher.commands("lister").len()
}

/// Landings listed the `doctests` and `allocations` families only to hold every check of
/// theirs back for the next stage.
#[test]
fn a_gate_does_not_list_a_family_it_could_run_no_check_of() {
    let world = held_world(&["src/a.py"], "doc:a");

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(lists(&world), 1, "only `zlint` is listed");
    assert_eq!(gated.run.unselectable, ["doc"]);
    assert_eq!(gated.run.outcomes, [(name("zlint:ok"), Outcome::Pass)]);
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(text.contains("1 family not listed, as no gate"), "{text}");
}

#[test]
fn a_held_family_is_listed_when_a_check_of_it_could_be_forced_or_is_protected() {
    // A check named after the edited file.
    let edited = held_world(&["src/a.py"], "doc:src/a.py");
    // Checks named like paths, where the change may add one.
    let paths = held_world(&["src/a.py"], "doc:src/other.py");
    let mut protected = held_world(&["src/a.py"], "doc:a");
    protected.ctx.config.rules.protected = vec!["doc".to_owned()];

    for world in [edited, paths, protected] {
        let gated = world.checks.gate(&world.ctx, &tree(), &landing());

        assert!(gated.run.unselectable.is_empty(), "{gated:?}");
        assert_eq!(lists(&world), 2, "{gated:?}");
    }
}

/// Two passes of one landing: the tip advances between them and changes a file that `zlint`
/// reads. Only a family that does not say its declaration is complete is listed again.
#[test]
fn a_second_pass_of_a_gate_reuses_a_completely_declared_listing() {
    for (complete, calls) in [(false, 2), (true, 1)] {
        let manifest = format!(
            "{}list_inputs = [\"src/a.py\"]\nlist_inputs_complete = {complete}\n",
            family("zlint", "", true)
        );
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = true;
        fs::create_dir_all(world.dir.join("src")).unwrap();
        fs::write(world.dir.join("src/a.py"), "narrow").unwrap();
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"zlint:ok\", \"inputs\":[\"src\"]}\n".to_owned();
        let pass = || {
            let gated = world.checks.gate(&world.ctx, &tree(), &landing());
            assert!(gated.run.passed(), "{gated:?}");
            assert_eq!(gated.run.outcomes, [(name("zlint:ok"), Outcome::Pass)]);
        };
        pass();
        assert_eq!(lists(&world), 1);
        world
            .git
            .set_object("src", Oid::new("b".repeat(40)).unwrap());
        pass();
        assert_eq!(lists(&world), calls, "complete = {complete}");
    }
}

const FIXTURE: &str = "script-fixtures:fixtures/sample/player";
const ALLOCATION: &str = "allocations:engine_core";

fn candidate_world() -> World {
    let manifest = [
        format!(
            "{}stage = \"candidate\"\nlist_inputs = [\"data/core.json\"]\n\
             digest_inputs = [\"data/core.json\"]\n",
            family("script-fixtures", "", false)
        ),
        format!(
            "{}stage = \"candidate\"\nlist_inputs = [\"data/core.json\"]\n\
             list_inputs_complete = true\n",
            family("allocations", "", false)
        ),
    ]
    .join("\n");
    let mut w = world(&manifest, &["src/a.py"], FakeHistory::default());
    w.ctx.config.gate.family_shares = true;
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.candidate.enabled = true;
    fs::create_dir_all(w.dir.join("data")).unwrap();
    fs::write(w.dir.join("data/core.json"), "{}").unwrap();
    w.git
        .set_object("data/core.json", Oid::new("a".repeat(40)).unwrap());
    *w.launcher.listing.lock().unwrap() = format!(
        "{{\"check\":\"{FIXTURE}\",\"digest\":\"sample\"}}\n\
         {{\"check\":\"{ALLOCATION}\"}}\n{{\"check\":\"allocations:other\"}}"
    );
    w.ctx.config.gate.stream_fail_fast = true;
    w.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    w
}

fn edit_candidate_inputs(w: &World) {
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    w.git
        .set_object("data/core.json", Oid::new("b".repeat(40)).unwrap());
    fs::write(w.dir.join("data/core.json"), "{\"edited\":true}").unwrap();
    w.git.set_tree_id(&w.dir, "changed");
}

/// A gate retry on the same tree reuses the fixture and allocation listing keys for scope.
#[test]
fn an_unchanged_landing_retry_reuses_candidate_listing_keys() {
    let w = candidate_world();
    let history = Arc::new(GateHistory::default());
    let gate = || {
        w.checks.gate_carrying_with_history(
            &w.ctx,
            &tree(),
            &landing(),
            None,
            &Excused::new(),
            &history,
        )
    };
    let first = gate();
    assert!(first.run.passed(), "{first:?}");
    assert!(first.run.outcomes.is_empty(), "{first:?}");
    assert_eq!(lists(&w), 2, "both cold families are listed");
    assert!(w.launcher.commands("runner").is_empty());

    let reads = w.git.object_id_calls();
    let retry = gate();
    assert!(retry.run.passed(), "{retry:?}");
    assert_eq!(retry.run.outcomes, first.run.outcomes);
    assert_eq!(retry.run.unselectable, ["allocations", "script-fixtures"]);
    assert_eq!(w.git.object_id_calls(), reads, "no listing inputs hashed");
    assert_eq!(lists(&w), 2);
    assert!(w.launcher.commands("runner").is_empty());

    edit_candidate_inputs(&w);
    let reads = w.git.object_id_calls();
    let changed = gate();
    assert!(changed.run.passed(), "{changed:?}");
    assert_eq!(changed.run.outcomes, first.run.outcomes);
    assert!(
        w.git.object_id_calls() > reads,
        "read the changed listing inputs"
    );
    assert_eq!(
        lists(&w),
        2,
        "the changed families are still held for the candidate"
    );
    let candidate = w.checks.regression_checks(&w.ctx, &tree()).unwrap();
    let names: BTreeSet<CheckName> = candidate
        .checks
        .into_iter()
        .filter(|check| check.runnable)
        .map(|check| check.check)
        .collect();
    assert_eq!(
        names,
        [name(ALLOCATION), name("allocations:other"), name(FIXTURE)].into()
    );
}

/// Named checks still run at new inputs and when a fresh result is required after a failure.
#[test]
fn named_candidate_retries_recheck_failures_and_changed_inputs() {
    let w = candidate_world();
    let named = [name(ALLOCATION), name(FIXTURE)];
    let recheck = |rerun| {
        w.checks
            .run_in_scope(&w.ctx, &tree(), &named, &RunOptions { rerun, ..landing() })
    };
    for check in [ALLOCATION, FIXTURE] {
        w.launcher.script(check, &[Some("fail"), Some("fail")]);
    }
    let failed = recheck(true);
    assert!(!failed.passed(), "{failed:?}");
    assert_eq!(
        failed.outcomes,
        [
            (name(ALLOCATION), Outcome::Fail),
            (name(FIXTURE), Outcome::Fail)
        ]
    );
    assert_eq!(
        w.launcher.commands("runner").len(),
        4,
        "confirm both failures"
    );

    let passed = [
        (name(ALLOCATION), Outcome::Pass),
        (name(FIXTURE), Outcome::Pass),
    ];
    assert_eq!(
        recheck(true).outcomes,
        passed,
        "rerun both after the failure"
    );
    assert_eq!(w.launcher.commands("runner").len(), 6);
    assert_eq!(recheck(false).outcomes, passed, "reuse both exact passes");
    assert_eq!(w.launcher.commands("runner").len(), 6);
    assert_eq!(lists(&w), 2, "all named retries kept the whole listings");

    edit_candidate_inputs(&w);
    assert_eq!(
        recheck(false).outcomes,
        passed,
        "both checks pass at new inputs"
    );
    assert_eq!(lists(&w), 4, "discover both changed inventories");
    let commands = w.launcher.commands("runner");
    assert_eq!(commands.len(), 8);
    assert!(
        commands
            .iter()
            .all(|args| { args.len() == 2 && [ALLOCATION, FIXTURE].contains(&args[1].as_str()) })
    );
}

const REPAIRED: &str = "suite:menu_tests::the_exit_quits_once";

/// A machine that keeps no listing, as a new container does. `suite` is a `nextest` family held
/// for the candidate, with test binaries of its own, over the same packages as the gate's `rust`.
fn new_container() -> World {
    let manifest = format!(
        "{MANIFEST}{}stage = \"candidate\"\n",
        MANIFEST
            .replace("rust-tests", "suite-tests")
            .replace("[family.rust]", "[family.suite]")
    );
    let mut world = workspace(&manifest, &["rust/crates/menu/src/lib.rs"]);
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.candidate.enabled = true;
    *world.launcher.nextest_run.lock().unwrap() = [
        "menu_tests::menu_tests$the_exit_quits_once",
        "inspect_tests::inspect_tests$keyboard_cancels_the_list",
        "cards_tests::cards_tests$exile",
    ]
    .map(|test| format!(r#"{{"type":"test","event":"ok","name":"{test}"}}"#))
    .join("\n");
    world
}

/// The products `world` asked to have built, each with every package it was asked for.
fn requested(world: &World) -> BTreeMap<String, BTreeSet<String>> {
    let mut products: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, product, packages) in world.builds.requests() {
        products.entry(product).or_default().extend(packages);
    }
    products
}

fn suite_outcomes(gated: &GateRun) -> Vec<(CheckName, Outcome)> {
    let mut outcomes = gated.run.outcomes.clone();
    outcomes.retain(|(check, _)| check.family() == "suite");
    outcomes
}

/// Landings in new containers built a held family's test binaries only to list their tests.
#[test]
fn a_new_container_builds_no_held_test_binaries_for_an_ordinary_landing() {
    let world = new_container();

    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(
        requested(&world).into_keys().collect::<Vec<_>>(),
        ["rust-tests"]
    );
    assert_eq!(gated.run.unselectable, ["suite"]);
    assert!(suite_outcomes(&gated).is_empty(), "{gated:?}");
}

#[test]
fn a_new_container_builds_and_runs_the_held_check_its_ticket_repairs() {
    let world = new_container();
    world
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            check: name(REPAIRED),
            ticket: "tk.7".parse().unwrap(),
            off: false,
            retiring: false,
        }]);

    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    assert!(gated.run.unselectable.is_empty(), "{gated:?}");
    let products = requested(&world);
    assert_eq!(
        products.keys().collect::<Vec<_>>(),
        ["rust-tests", "suite-tests"]
    );
    assert!(
        products["suite-tests"].contains("menu_tests"),
        "{products:?}"
    );
    assert!(
        !products["suite-tests"].contains("cards_tests"),
        "{products:?}"
    );
    assert!(
        suite_outcomes(&gated).contains(&(name(REPAIRED), Outcome::Pass)),
        "{gated:?}"
    );
}

#[test]
fn a_candidate_sweep_still_builds_and_lists_every_held_test() {
    let world = new_container();
    let gated = land(&world);
    assert_eq!(gated.run.unselectable, ["suite"]);

    let sweep = world.checks.regression_checks(&world.ctx, &tree()).unwrap();

    assert!(requested(&world).contains_key("suite-tests"));
    let held: BTreeSet<CheckName> = (sweep.checks.into_iter())
        .filter(|check| check.runnable && check.check.family() == "suite")
        .map(|check| check.check)
        .collect();
    assert_eq!(
        held,
        [
            name(REPAIRED),
            name("suite:inspect_tests::keyboard_cancels_the_list"),
            name("suite:cards_tests::exile"),
        ]
        .into()
    );
}
