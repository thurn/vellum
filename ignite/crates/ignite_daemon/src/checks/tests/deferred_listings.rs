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
