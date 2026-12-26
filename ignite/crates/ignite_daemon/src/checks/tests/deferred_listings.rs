//! A landing gate that prices builds (`gate.zero_extra_builds`) builds only the products it
//! planned to build. A family whose listing needs any other product is left to tip
//! verification, even when the gate finds out only while listing it.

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
