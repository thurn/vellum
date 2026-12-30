use super::*;

const RUST: &str = r#"
[family.rust]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["rust-tests"]
inputs = ["crate-closure", "rust/.config/nextest.toml"]

[product.rust-tests]
build = "cargo nextest run --no-run {packages}"
dir = "rust"
inputs = ["crate-closure"]
outputs = ["rust/target"]
"#;

const SHOTS: &str = r#"
[family.shots]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
needs = ["cli", "ui-deps"]
resources = ["browser-pages"]
list = "node ui/scripts/capture.mjs --list"
run = "node ui/scripts/capture.mjs {checks}"
inputs = ["ui/src/**", "ui/shots.json", "crate:game_cli"]

[product.cli]
build = "cargo build -p game_cli"
inputs = ["crate:game_cli"]
outputs = ["rust/target"]

[product.ui-deps]
build = "npm ci"
dir = "ui"
inputs = ["ui/package-lock.json"]
outputs = ["ui/node_modules"]
"#;

fn files(list: &[(&str, &str)]) -> Vec<(PathBuf, String)> {
    list.iter()
        .map(|(p, t)| (PathBuf::from(p), (*t).to_owned()))
        .collect()
}

#[test]
fn parses_the_document_examples() {
    let manifest = Manifest::from_files(&files(&[
        ("checks/rust.toml", RUST),
        ("checks/ui.toml", SHOTS),
    ]))
    .unwrap();
    let rust = &manifest.families["rust"];
    assert_eq!(rust.group, "rust");
    assert!(rust.family.platforms.is_any());
    assert_eq!(rust.family.inputs[0], InputPattern::CrateClosure);
    let shots = &manifest.families["shots"].family;
    assert_eq!(shots.platforms, Platforms::Each(vec![Os::Macos]));
    assert_eq!(shots.inputs[2], InputPattern::Crate("game_cli".to_owned()));
    assert_eq!(manifest.products["rust-tests"].outputs, ["rust/target"]);
    assert_eq!(manifest.product_groups["rust-tests"], "rust");
}

#[test]
fn list_needs_names_declared_products_only() {
    let text = |list_needs: &str| {
        format!(
            "[family.f]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
                 list_needs = {list_needs}\nlist = \"l\"\nrun = \"r\"\ninputs = [\"x\"]\n\
                 [product.a]\nbuild = \"b\"\ninputs = [\"x\"]\noutputs = [\"o\"]\n"
        )
    };
    let load = |t: String| Manifest::from_files(&[("f.toml".into(), t)]);
    assert!(load(text("[\"a\"]")).is_ok());
    assert_eq!(
        load(text("[\"zzz\"]")).unwrap_err().key,
        "family.f.list_needs[0]"
    );
}

#[test]
fn a_missing_product_names_the_file_and_key() {
    let error = Manifest::from_files(&files(&[(
        "checks/rust.toml",
        &RUST[..RUST.find("[product").unwrap()],
    )]))
    .unwrap_err();
    assert_eq!(error.key, "family.rust.needs[0]");
    assert_eq!(error.file, PathBuf::from("checks/rust.toml"));
}

#[test]
fn a_duplicate_family_names_both_files() {
    let error = Manifest::from_files(&files(&[("checks/a.toml", RUST), ("checks/b.toml", RUST)]))
        .unwrap_err();
    assert_eq!(error.file, PathBuf::from("checks/b.toml"));
    assert_eq!(error.key, "family.rust");
    assert!(error.message.contains("checks/a.toml"));
}

#[test]
fn field_errors_name_the_key() {
    let text = SHOTS.replace("list = \"node ui/scripts/capture.mjs --list\"\n", "");
    let error = Manifest::from_files(&files(&[("checks/ui.toml", &text)])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "checks/ui.toml: family.shots.list: is required for the jsonl adapter"
    );
    let text = RUST.replace("platforms = \"any\"", "platforms = \"anywhere\"");
    let error = Manifest::from_files(&files(&[("checks/rust.toml", &text)])).unwrap_err();
    assert!(error.message.contains("platforms"), "{error}");
    let text = RUST.replace("kind = ", "knid = ");
    assert!(Manifest::from_files(&files(&[("checks/rust.toml", &text)])).is_err());
}

#[test]
fn unknown_manifest_keys_are_reported_but_not_refused() {
    let text = RUST.replace("platforms = \"any\"", "platforms = \"any\"\nfuture = 1");
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &text)])).unwrap();
    assert_eq!(
        manifest,
        Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap()
    );
    assert_eq!(unknown, ["checks/rust.toml: family.rust.future"]);
}

#[test]
fn only_an_exploration_family_has_a_next_command() {
    let explore = SHOTS
        .replace("kind = \"regression\"", "kind = \"exploration\"")
        .replace(
            "[family.shots]\n",
            "[family.shots]\nnext = \"node seeds.mjs\"\n",
        );
    let manifest = Manifest::from_files(&files(&[("checks/ui.toml", &explore)])).unwrap();
    let shots = &manifest.families["shots"].family;
    assert_eq!(shots.next.as_deref(), Some("node seeds.mjs"));
    let text = SHOTS.replace("kind = \"regression\"", "kind = \"exploration\"");
    let error = Manifest::from_files(&files(&[("checks/ui.toml", &text)])).unwrap_err();
    assert_eq!(error.key, "family.shots.next");
    let text = SHOTS.replace(
        "[family.shots]\n",
        "[family.shots]\nnext = \"node seeds.mjs\"\n",
    );
    let error = Manifest::from_files(&files(&[("checks/ui.toml", &text)])).unwrap_err();
    assert_eq!(error.key, "family.shots.next");
}

#[test]
fn package_inputs_belong_to_their_package_alone() {
    let text = RUST.replace(
        "\n[product.rust-tests]",
        "[family.rust.package_inputs]\ncore = [\"data/cards/**\", \"crate:extra\"]\n\n\
             [product.rust-tests]",
    );
    let manifest = Manifest::from_files(&files(&[("checks/rust.toml", &text)])).unwrap();
    let rust = &manifest.families["rust"].family;
    assert_eq!(
        rust.package_patterns(Some("core")),
        [
            InputPattern::Path("data/cards/**".to_owned()),
            InputPattern::Crate("extra".to_owned())
        ]
    );
    assert!(rust.package_patterns(Some("other")).is_empty());
    assert!(rust.package_patterns(None).is_empty());
    let without = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert!(without.families["rust"].family.package_inputs.is_empty());
}

#[test]
fn package_inputs_refuse_an_empty_list_and_crate_closure() {
    for (list, message) in [
        ("[]", "must name"),
        ("[\"crate-closure\"]", "belongs in the family's inputs"),
    ] {
        let text = RUST.replace(
            "\n[product.rust-tests]",
            &format!("[family.rust.package_inputs]\ncore = {list}\n\n[product.rust-tests]"),
        );
        let error = Manifest::from_files(&files(&[("checks/rust.toml", &text)])).unwrap_err();
        assert_eq!(error.key, "family.rust.package_inputs.core");
        assert!(error.message.contains(message), "{error}");
    }
}

#[test]
fn digest_inputs_are_read_and_refuse_crate_closure() {
    let declare = |list: &str| {
        RUST.replace(
            "\n[product.rust-tests]",
            &format!("digest_inputs = {list}\n\n[product.rust-tests]"),
        )
    };
    let text = declare("[\"data/pins.json\"]");
    let manifest = Manifest::from_files(&files(&[("checks/rust.toml", &text)])).unwrap();
    assert_eq!(
        manifest.families["rust"].family.digest_inputs,
        [InputPattern::Path("data/pins.json".to_owned())]
    );
    let text = declare("[\"crate-closure\"]");
    let error = Manifest::from_files(&files(&[("checks/rust.toml", &text)])).unwrap_err();
    assert_eq!(error.key, "family.rust.digest_inputs");
}

#[test]
fn input_patterns_round_trip() {
    for text in [
        "crate-closure",
        "crate:core",
        "crate-lib:core",
        "crate-build:core",
        "ui/src/**",
    ] {
        let pattern = InputPattern::from(text.to_owned());
        assert_eq!(String::from(pattern), text);
    }
    assert_eq!(
        InputPattern::from("crate-lib:core".to_owned()),
        InputPattern::CrateLib("core".to_owned())
    );
}

/// `RUST` with one more family, `rust-slow`, that may name a covering family.
fn covered(covered_by: &str) -> Vec<(PathBuf, String)> {
    let slow = RUST
        .split("\n[product.rust-tests]")
        .next()
        .unwrap()
        .replace("[family.rust]", "[family.rust-slow]");
    let text = format!("{RUST}\n{slow}{covered_by}\n");
    files(&[("checks/rust.toml", &text)])
}

#[test]
fn covered_by_names_the_family_that_covers_another() {
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&covered("covered_by = \"rust\"")).unwrap();
    assert_eq!(manifest.covered_by["rust-slow"], "rust");
    assert_eq!(manifest.covered_by.len(), 1);
    assert!(unknown.is_empty(), "{unknown:?}");
}

#[test]
fn covered_by_refuses_an_unknown_family_and_a_cycle() {
    let error = Manifest::from_files(&covered("covered_by = \"nothing\"")).unwrap_err();
    assert_eq!(error.key, "family.rust-slow.covered_by");
    assert!(error.message.contains("no family named"), "{error}");

    let error = Manifest::from_files(&covered("covered_by = \"rust-slow\"")).unwrap_err();
    assert!(error.message.contains("covers itself"), "{error}");

    // A chain back to the start is refused too: rust covered by rust-slow, covered by rust.
    let mut cycle = covered("covered_by = \"rust\"");
    cycle[0].1 = cycle[0].1.replacen(
        "[family.rust]\n",
        "[family.rust]\ncovered_by = \"rust-slow\"\n",
        1,
    );
    let error = Manifest::from_files(&cycle).unwrap_err();
    assert!(error.message.contains("covers itself"), "{error}");
}

#[test]
fn always_when_narrows_the_always_set_to_changes_it_names() {
    let lint = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\nalways = true\nalways_when = [\"rust/viewer/**\"]\nalways_unless = [\"ui/**\"]\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &lint)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    let family = &manifest.families["rust"].family;
    let changed = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
    assert!(family.always_for(&changed(&["rust/viewer/src/main.rs"])));
    assert!(family.always_for(&changed(&["rust/game/a.rs", "rust/viewer/Cargo.toml"])));
    assert!(!family.always_for(&changed(&["rust/game/a.rs"])));
    assert!(!family.always_for(&changed(&["rust/viewer/src/main.rs", "ui/a.rs"])));

    // Without `always_when`, `always` holds for every change, and without `always`, for none.
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    let plain = &plain.families["rust"].family;
    assert!(!plain.always_for(&changed(&["rust/viewer/src/main.rs"])));
    let mut always = plain.clone();
    always.always = true;
    assert!(always.always_for(&changed(&["rust/game/a.rs"])));
}

#[test]
fn gate_inputs_force_only_the_checks_whose_name_prefix_they_are_keyed_by() {
    let family = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ngate_inputs = { \"rust:a::relink\" = [\"rust/Cargo.toml\"] }\n",
        1,
    );
    let manifest = Manifest::from_files(&files(&[("checks/rust.toml", &family)])).unwrap();
    let family = &manifest.families["rust"].family;
    let changed = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
    let touched = |check: &str, paths: &[&str]| {
        family
            .touched_gate_inputs(&changed(paths))
            .iter()
            .any(|prefix| check.starts_with(prefix))
    };
    // Both parameterized variants of the keyed test are forced when the listed path changes.
    assert!(touched("rust:a::relink[dev]", &["rust/Cargo.toml"]));
    assert!(touched("rust:a::relink[test]", &["rust/Cargo.toml"]));
    // An unrelated change, or an unrelated check, keeps its normal score.
    assert!(!touched("rust:a::relink[dev]", &["rust/src/lib.rs"]));
    assert!(!touched("rust:a::other", &["rust/Cargo.toml"]));
    // A replay runs them again only where the family says so.
    let edited = changed(&["rust/Cargo.toml"]);
    assert!(family.replayed_gate_inputs(&edited).is_empty());
    let mut replayed = family.clone();
    replayed.gate_inputs_run_on_replay = true;
    assert_eq!(replayed.replayed_gate_inputs(&edited), ["rust:a::relink"]);
    assert!(
        replayed
            .replayed_gate_inputs(&changed(&["rust/src/lib.rs"]))
            .is_empty()
    );
}

#[test]
fn builds_marks_a_family_whose_checks_fail_when_the_code_does_not_compile() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert!(!plain.families["rust"].family.builds);
    let builds = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\nbuilds = true\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &builds)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert!(manifest.families["rust"].family.builds);
}

#[test]
fn deferral_names_only_the_platforms_that_run_a_family() {
    let named = SHOTS.replace(
        "platforms = [\"macos\"]",
        "platforms = [\"macos\", \"windows\"]\ndefer_platforms = [\"windows\"]",
    );
    let load = |text: &str| Manifest::from_files(&files(&[("checks/test.toml", text)]));
    let manifest = load(&named).unwrap();
    assert_eq!(
        manifest.families["shots"].family.defer_platforms,
        [Os::Windows]
    );
    assert!(
        load(SHOTS).unwrap().families["shots"]
            .family
            .defer_platforms
            .is_empty()
    );

    for platforms in ["[\"macos\"]", "\"any\""] {
        let undeclared = named.replace("[\"macos\", \"windows\"]", platforms);
        assert_eq!(
            load(&undeclared).unwrap_err().key,
            "family.shots.defer_platforms"
        );
    }
}

#[test]
fn tip_and_native_batch_settings_can_be_combined() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert!(!plain.families["rust"].family.single_batch);
    assert!(!plain.families["rust"].family.native_per_check);
    let batched = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\nsingle_batch = true\nnative_per_check = true\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &batched)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert!(manifest.families["rust"].family.single_batch);
    assert!(manifest.families["rust"].family.native_per_check);
}

#[test]
fn a_family_can_ask_to_start_beside_the_listing() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert!(!plain.families["rust"].family.early);
    let early = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\nearly = true\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &early)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert!(manifest.families["rust"].family.early);
}

#[test]
fn digest_changes_run_in_gate_requires_jsonl_and_digest_inputs() {
    let valid = SHOTS.replace(
        "platforms = [\"macos\"]",
        "platforms = [\"macos\", \"linux\"]\ndefer_platforms = [\"linux\"]\n\
         digest_changes_run_in_gate = true\ndigest_inputs = [\"data/faults.json\"]",
    );
    let load = |text: &str| Manifest::from_files(&files(&[("checks/test.toml", text)]));
    let manifest = load(&valid).unwrap();
    let family = &manifest.families["shots"].family;
    assert!(family.digest_changes_run_in_gate);
    assert_eq!(family.required_platforms(), [Os::Macos]);
    assert_eq!(
        family.digest_gate_patterns(&["data/faults.json".to_owned()]),
        ["**"]
    );
    assert!(
        family
            .digest_gate_patterns(&["src/lib.rs".to_owned()])
            .is_empty()
    );

    let missing_inputs = SHOTS.replace(
        "platforms = [\"macos\"]",
        "platforms = [\"macos\"]\ndigest_changes_run_in_gate = true",
    );
    assert_eq!(
        load(&missing_inputs).unwrap_err().key,
        "family.shots.digest_changes_run_in_gate"
    );

    let nextest = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ndigest_changes_run_in_gate = true\n\
         digest_inputs = [\"data/faults.json\"]\n",
        1,
    );
    assert_eq!(
        Manifest::from_files(&files(&[("checks/rust.toml", &nextest)]))
            .unwrap_err()
            .key,
        "family.rust.digest_changes_run_in_gate"
    );
}

#[test]
fn explicit_paths_narrow_the_digest_gate_trigger() {
    let paths = "digest_gate_inputs = { \"replay:*/forge\" = [\"src/export.py\"] }";
    let gated = SHOTS.replace(
        "platforms = [\"macos\"]",
        &format!(
            "platforms = [\"macos\"]\ndigest_changes_run_in_gate = true\n\
             digest_inputs = [\"data/**\"]\n{paths}"
        ),
    );
    let load =
        |text: &str| Manifest::from_files_with_unknown(&files(&[("checks/test.toml", text)]));
    let (manifest, unknown) = load(&gated).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    let family = &manifest.families["shots"].family;
    assert_eq!(
        family.digest_gate_patterns(&["src/export.py".to_owned()]),
        ["replay:*/forge"]
    );
    for path in ["data/faults.json", "src/reader.py"] {
        assert!(family.digest_gate_patterns(&[path.to_owned()]).is_empty());
    }

    let disabled = gated.replace("digest_changes_run_in_gate = true\n", "");
    assert_eq!(
        load(&disabled).unwrap_err().key,
        "family.shots.digest_gate_inputs"
    );
}

#[test]
fn tip_claim_seconds_is_a_family_claim_length_above_zero() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert_eq!(plain.families["rust"].family.tip_claim_seconds, None);
    let set = |seconds: &str| {
        RUST.replacen(
            "needs = [\"rust-tests\"]\n",
            &format!("needs = [\"rust-tests\"]\ntip_claim_seconds = {seconds}\n"),
            1,
        )
    };
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &set("300"))])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert_eq!(
        manifest.families["rust"].family.tip_claim_seconds,
        Some(300)
    );
    let error = Manifest::from_files(&files(&[("checks/rust.toml", &set("0"))])).unwrap_err();
    assert_eq!(error.key, "family.rust.tip_claim_seconds");
}

#[test]
fn test_limit_caps_the_checks_one_ignite_test_runs() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert_eq!(plain.families["rust"].family.test_limit, None);
    let limited = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ntest_limit = 2000\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &limited)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert_eq!(manifest.families["rust"].family.test_limit, Some(2000));
}

#[test]
fn test_limit_cpu_minutes_caps_the_recorded_cost_one_ignite_test_runs() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert_eq!(plain.families["rust"].family.test_limit_cpu_minutes, None);
    let limited = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ntest_limit_cpu_minutes = 30\n",
        1,
    );
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &limited)])).unwrap();
    assert!(unknown.is_empty(), "{unknown:?}");
    assert_eq!(
        manifest.families["rust"].family.test_limit_cpu_minutes,
        Some(30)
    );
}

#[test]
fn stage_defaults_to_the_gate_and_reads_tip_and_after_master() {
    let plain = Manifest::from_files(&files(&[("checks/rust.toml", RUST)])).unwrap();
    assert_eq!(plain.families["rust"].family.stage, Stage::Gate);
    for (text, stage) in [("tip", Stage::Tip), ("after-master", Stage::AfterMaster)] {
        let staged = RUST.replacen(
            "needs = [\"rust-tests\"]\n",
            &format!("needs = [\"rust-tests\"]\nstage = \"{text}\"\n"),
            1,
        );
        let (manifest, unknown) =
            Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &staged)])).unwrap();
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(manifest.families["rust"].family.stage, stage);
    }
}

#[test]
fn any_of_parses_names_its_home_platform_and_is_validated() {
    let load = |platforms: &str| {
        let text = SHOTS.replace("platforms = [\"macos\"]", platforms);
        Manifest::from_files(&files(&[("checks/test.toml", &text)]))
    };
    let manifest =
        load("platforms = { any_of = [\"linux\", \"macos\"] }\ndefer_platforms = [\"linux\"]")
            .unwrap();
    let family = &manifest.families["shots"].family;
    assert_eq!(
        family.platforms,
        Platforms::AnyOf(vec![Os::Linux, Os::Macos])
    );
    assert!(family.platforms.supports(Os::Linux));
    assert!(family.platforms.supports(Os::Macos));
    assert!(!family.platforms.supports(Os::Windows));
    assert!(!family.platforms.is_any());
    assert_eq!(family.platforms.tip_platforms(), Some(&[Os::Linux][..]));
    // Deferring the home platform leaves tip verification nothing to wait for, as it does for
    // `platforms = ["linux"]`.
    assert!(family.required_platforms().is_empty());
    let home = load("platforms = { any_of = [\"linux\", \"macos\"] }").unwrap();
    assert_eq!(
        home.families["shots"].family.required_platforms(),
        [Os::Linux]
    );

    for (platforms, message) in [
        ("platforms = { any_of = [\"linux\"] }", "at least two"),
        ("platforms = { any_of = [\"linux\", \"linux\"] }", "twice"),
    ] {
        let error = load(platforms).unwrap_err();
        assert_eq!(error.key, "family.shots.platforms", "{error}");
        assert!(error.message.contains(message), "{error}");
    }
    let error =
        load("platforms = { any_of = [\"linux\", \"macos\"] }\ndefer_platforms = [\"windows\"]")
            .unwrap_err();
    assert_eq!(error.key, "family.shots.defer_platforms");
    assert!(load("platforms = { one_of = [\"linux\", \"macos\"] }").is_err());
}

#[test]
fn a_landing_gate_admits_an_any_of_family_only_through_its_dispatch_paths() {
    let load = |extra: &str| {
        let text = SHOTS.replace("platforms = [\"macos\"]", extra);
        Manifest::from_files(&files(&[("checks/test.toml", &text)])).unwrap()
    };
    let changed = |path: &str| vec![path.to_owned()];
    let named = load(
        "platforms = { any_of = [\"linux\", \"macos\"] }\ndispatch_paths = [\"ui/shots.json\"]",
    );
    let family = &named.families["shots"].family;
    assert!(family.gate_admits(&changed("ui/shots.json")));
    // `ui/src/**` is an input, but inputs alone never add the family to a gate.
    assert!(!family.gate_admits(&changed("ui/src/app.ts")));
    let unnamed = load("platforms = { any_of = [\"linux\", \"macos\"] }");
    assert!(
        !unnamed.families["shots"]
            .family
            .gate_admits(&changed("ui/shots.json"))
    );
    let each = load("platforms = [\"macos\"]");
    assert!(
        each.families["shots"]
            .family
            .gate_admits(&changed("ui/src/app.ts"))
    );
}

/// A family that lists one of macOS and Linux and requires itself from its ordinary inputs keeps
/// tickets off the other system; one that lists both, names its host paths in `dispatch_paths`,
/// or defers every platform it lists does not.
#[test]
fn a_family_tying_ordinary_inputs_to_one_system_fails_the_lint() {
    let load = |text: &str| Manifest::from_files(&files(&[("checks/ui.toml", text)])).unwrap();
    let tied = load(SHOTS);
    assert_eq!(
        tied.families["shots"].family.ties_ordinary_work_from(),
        Some(Os::Linux)
    );
    let lines = tied.system_ties();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("family shots ties ordinary work to one system"));
    assert!(lines[0].contains("linux machine"), "{}", lines[0]);

    let linux_only = SHOTS.replace(r#"["macos"]"#, r#"["linux"]"#);
    assert_eq!(
        load(&linux_only).families["shots"]
            .family
            .ties_ordinary_work_from(),
        Some(Os::Macos)
    );

    let passing = [
        SHOTS.replace(
            r#"platforms = ["macos"]"#,
            "platforms = [\"macos\", \"windows\", \"linux\"]\n\
             defer_platforms = [\"windows\", \"linux\"]",
        ),
        SHOTS.replace(
            r#"platforms = ["macos"]"#,
            "platforms = [\"macos\"]\ndispatch_paths = [\"ui/shots.json\"]",
        ),
        SHOTS.replace(
            r#"platforms = ["macos"]"#,
            "platforms = [\"macos\"]\ndefer_platforms = [\"macos\"]",
        ),
        SHOTS.replace(r#"platforms = ["macos"]"#, "platforms = [\"windows\"]"),
    ];
    for text in passing {
        let lines = load(&text).system_ties();
        assert!(lines.is_empty(), "{text}\n{lines:?}");
    }
}

#[test]
fn check_inputs_name_paths_of_a_jsonl_family() {
    let load = |text: &str| Manifest::from_files(&files(&[("checks/test.toml", text)]));
    let with = |inputs: &str| {
        SHOTS.replace(
            "platforms = [\"macos\"]",
            &format!("platforms = [\"macos\"]\ncheck_inputs = {inputs}"),
        )
    };
    let manifest = load(&with("[\"ui/fixtures.json\"]")).unwrap();
    assert_eq!(
        manifest.families["shots"].family.check_inputs,
        ["ui/fixtures.json"]
    );
    assert_eq!(
        load(&with("[\"crate:game_cli\"]")).unwrap_err().key,
        "family.shots.check_inputs"
    );
    let nextest = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ncheck_inputs = [\"data/faults.json\"]\n",
        1,
    );
    assert_eq!(load(&nextest).unwrap_err().key, "family.rust.check_inputs");
}

#[test]
fn the_priced_gate_uses_only_its_own_trigger_and_rollback_restores_the_legacy_one() {
    for paths in [r#"["client/**"]"#, "[]"] {
        let source = RUST.replacen(
            "needs = [\"rust-tests\"]\n",
            &format!(
                "needs = [\"rust-tests\"]\nalways = true\nzero_extra_builds_always_when = {paths}\n"
            ),
            1,
        );
        let manifest = Manifest::from_files(&files(&[("checks/rust.toml", &source)])).unwrap();
        let original = &manifest.families["rust"].family;
        for enabled in [false, true, false] {
            let mut active = original.clone();
            active.apply_gate_policy(enabled);
            assert_eq!(active.always_for(&["engine/a.rs".into()]), !enabled);
            assert_eq!(
                active.always_for(&["client/a.rs".into()]),
                !enabled || paths != "[]"
            );
        }
    }
}

#[test]
fn a_replacement_family_is_dormant_on_rollout_and_rollback() {
    let source = RUST.replace(
        "[family.rust]",
        r#"
[family.boundary]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["rust-tests"]
inputs = ["crate-closure"]
always = true
zero_extra_builds_only = true

[family.rust]
legacy_always_when = ["ui/**"]
covered_by = "boundary"
"#,
    );
    let manifest = Manifest::from_files(&files(&[("checks/rust.toml", &source)])).unwrap();
    assert!(!manifest.families["rust"].family.always);
    for active in [false, true, false] {
        let mut applied = manifest.clone();
        applied.apply_gate_policy(active);
        assert_eq!(applied.families.contains_key("boundary"), active);
        assert_eq!(applied.covered_by.contains_key("rust"), active);
        assert_eq!(
            applied.families["rust"]
                .family
                .always_for(&["ui/file".into()]),
            !active
        );
        assert!(
            !applied.families["rust"]
                .family
                .always_for(&["game/file".into()])
        );
    }
}

#[test]
fn listing_inputs_opt_in_only_with_repository_paths() {
    let parse = |field: &str| {
        let text = RUST.replace("[family.rust]", &format!("[family.rust]\n{field}"));
        Manifest::from_files(&files(&[("checks/rust.toml", &text)]))
    };
    let old = parse("").unwrap();
    assert!(
        parse(r#"gate_list_paths = ["rust/**/*.rs"]"#)
            .unwrap_err()
            .to_string()
            .contains("gate_list_paths")
    );
    assert!(
        parse(r#"list_groups = ["groups"]"#)
            .unwrap_err()
            .to_string()
            .contains("list_groups")
    );
    // A listing that depends on the stage can list groups too, under the key's old name as well.
    for key in ["list_groups", "test_list_groups"] {
        let text = format!(
            "[family.replays]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
             inputs = [\"src/**\"]\nlist = \"list --stage {{stage}}\"\nrun = \"run {{checks}}\"\n\
             {key} = [\"groups\"]\n"
        );
        let parsed = Manifest::from_files(&files(&[("checks/replays.toml", &text)])).unwrap();
        assert_eq!(parsed.families["replays"].family.list_groups, ["groups"]);
    }
    let off = parse("list_inputs = []").unwrap();
    assert_eq!(old, off);
    assert!(
        !serde_json::to_string(&old.families["rust"].family)
            .unwrap()
            .contains("list_inputs")
    );
    let new = parse(r#"list_inputs = ["rust/**/*.rs"]"#).unwrap();
    assert_eq!(new.families["rust"].family.list_inputs, ["rust/**/*.rs"]);
    for bad in [
        "",
        "../above",
        "crate-closure",
        "crate:x",
        "/outside",
        "C:/outside",
    ] {
        let error = parse(&format!(r#"list_inputs = ["{bad}"]"#)).unwrap_err();
        assert!(error.to_string().contains("list_inputs"));
    }
}

#[test]
fn old_manifests_keep_candidate_coverage_and_short_or_unknown_schedules_are_rejected() {
    let read = |fields: &str| {
        Manifest::from_files(&files(&[(
            "checks/rust.toml",
            &RUST.replace("kind =", &format!("{fields}\nkind =")),
        )]))
    };
    let manifest = read("").unwrap();
    let family = &manifest.families["rust"].family;
    assert_eq!(family.native_tier, NativeTier::Candidate);
    assert_eq!(family.schedule_hours.get(), 6);
    assert!(read("native_tier = \"nightly\"").is_err());
    assert!(read("schedule_hours = 0").is_err());
    let manifest = read("native_tier = \"scheduled\"\nschedule_hours = 24").unwrap();
    let family = &manifest.families["rust"].family;
    assert_eq!(family.native_tier, NativeTier::Scheduled);
    assert_eq!(family.schedule_hours.get(), 24);
}

#[test]
fn only_portable_nightly_regressions_can_use_a_scheduled_cloud_assignment() {
    let read = |tier: &str, hours: u16, platforms: &str| {
        let text=RUST.replace("kind =",&format!("schedule_cloud = true\nnative_tier = \"{tier}\"\nschedule_hours = {hours}\nkind ="))
            .replace("platforms = \"any\"",&format!("platforms = {platforms}"));
        Manifest::from_files(&files(&[("checks/rust.toml", &text)]))
    };
    assert!(read("scheduled", 24, "\"any\"").is_ok());
    assert!(read("candidate", 24, "\"any\"").is_err());
    assert!(read("scheduled", 6, "\"any\"").is_err());
    assert!(read("scheduled", 24, "[\"macos\"]").is_err());
}

#[test]
fn only_a_scheduled_suite_on_a_canonical_host_can_draw_on_the_reserve_when_due() {
    let read = |keys: &str| {
        let text = RUST.replace(
            "kind =",
            &format!("schedule_reserved = true\n{keys}\nkind ="),
        );
        Manifest::from_files(&files(&[("checks/rust.toml", &text)]))
    };
    let manifest = read("native_tier = \"scheduled\"\nschedule_hours = 24").unwrap();
    assert!(manifest.families["rust"].family.schedule_reserved);
    assert!(read("native_tier = \"candidate\"").is_err());
    assert!(
        read("native_tier = \"scheduled\"\nschedule_hours = 24\nschedule_cloud = true").is_err()
    );
}

#[path = "shares_tests.rs"]
mod shares_tests;

/// A check runs a product's programs from the one snapshot of its newest build, so they lie in a
/// directory that checks read, and the build does not depend on the packages asked for.
#[test]
fn programs_lie_in_a_directory_checks_read_and_need_one_build() {
    let parse = |build: &str, program: &str| {
        let text = format!(
            "[product.a]\nbuild = \"{build}\"\ninputs = [\"x\"]\noutputs = [\"units\", \"out\"]\n\
             used_outputs = [\"out\"]\nprograms = [\"{program}\"]\n"
        );
        Manifest::from_files(&files(&[("a.toml", &text)]))
    };
    let parsed = parse("make", "out/debug/tool").unwrap();
    assert_eq!(parsed.products["a"].programs, ["out/debug/tool"]);
    for (build, program) in [
        ("make", "units/tool"),
        ("make", "out/../tool"),
        ("make {packages}", "out/tool"),
    ] {
        let error = parse(build, program).unwrap_err();
        assert_eq!(error.key, "product.a.programs", "{build}, {program}");
    }
}

#[test]
fn gate_edited_packages_requires_always() {
    let valid = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\nalways = true\ngate_edited_packages = true\n",
        1,
    );
    let (manifest, _) =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &valid)])).unwrap();
    assert!(manifest.families["rust"].family.gate_edited_packages);

    let invalid = RUST.replacen(
        "needs = [\"rust-tests\"]\n",
        "needs = [\"rust-tests\"]\ngate_edited_packages = true\n",
        1,
    );
    let error =
        Manifest::from_files_with_unknown(&files(&[("checks/rust.toml", &invalid)])).unwrap_err();
    assert_eq!(error.key, "family.rust.gate_edited_packages");
}
