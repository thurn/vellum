//! What the passes of a landing build in a cloud container's checkout, with the real build
//! manager, rebase and look for an extra build pack. The fake gate only says when a pass builds.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ignite_core::config::CloudPackConfig;
use ignite_core::ids::TreeId;
use ignite_core::protocol::{Class, Usage};
use ignite_core::traits::{BuildResult, Builds, CommandSpec, Launcher, Rebase, RunResult};
use ignite_git::{GitCli, refs};

use super::*;
use crate::build::{BuildManager, BuildSettings, DirectoryTrees};
use crate::cloud_trees::Repack;
use crate::trees::tests::{Fixture, git};
use crate::trees::{CHECKOUT_TREE, Trees, local_pack_kind};

const KIND: &str = "extra";

/// Counts the builds that start. The nth leaves `out/own-<n>`, which a pack unpacked over the
/// tree's build removes.
struct Compiler {
    started: Arc<AtomicUsize>,
    checkout: PathBuf,
}

impl Launcher for Compiler {
    fn run(&self, _: &CommandSpec) -> RunResult {
        let n = self.started.fetch_add(1, Ordering::SeqCst) + 1;
        write(&self.checkout, &format!("out/own-{n}"), "built here");
        RunResult {
            exit: Some(0),
            output: PathBuf::new(),
            usage: Usage::default(),
            hung: false,
        }
    }
}

/// A container's checkout of a workspace in which `sim` depends on `core`, and whose branch edits
/// `core`.
struct Container {
    checkout: PathBuf,
    builds: Arc<BuildManager>,
    started: Arc<AtomicUsize>,
    _trees: Trees,
    _fixture: Fixture,
}

fn write(checkout: &Path, path: &str, text: &str) {
    let path = checkout.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

impl Container {
    /// The tree unpacked the pack of the first commit, after which `sim` changed, when `unpacked`,
    /// and no pack otherwise.
    fn new(unpacked: bool) -> Self {
        let fixture = Fixture::checkout_only(1);
        let checkout = fixture.repo.clone();
        let package = |name: &str, rest: &str| {
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{rest}")
        };
        for (path, text) in [
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"core\", \"sim\"]\nresolver = \"3\"\n",
            ),
            ("Cargo.lock", "version = 4\n"),
            ("core/Cargo.toml", &package("core", "")),
            ("core/src/lib.rs", ""),
            (
                "sim/Cargo.toml",
                &package("sim", "[dependencies]\ncore = { path = \"../core\" }\n"),
            ),
            ("sim/src/lib.rs", ""),
        ] {
            write(&checkout, path, text);
        }
        let container = Self::over(fixture, checkout);
        let packed = container.commit("the workspace");
        if unpacked {
            let record = format!(".clone.cloud-pack-{KIND}");
            let record = container.checkout.with_file_name(record);
            fs::write(record, format!("{packed}\n")).unwrap();
        }
        write(
            &container.checkout,
            "sim/src/lib.rs",
            "// before the branch",
        );
        container.commit("landed before the branch");
        git(&container.checkout, &["checkout", "--quiet", "-b", "work"]);
        write(&container.checkout, "core/src/lib.rs", "// the branch");
        container.commit("the branch");
        container
    }

    fn over(fixture: Fixture, checkout: PathBuf) -> Self {
        let db = checkout.with_file_name("local.db");
        let open = || ignite_store::local::open(&db).unwrap();
        let started = Arc::new(AtomicUsize::new(0));
        let mut manifest = ignite_core::manifest::Manifest::default();
        let tests = serde_json::from_value(serde_json::json!({
            "build": "cargo test --no-run --workspace",
            "inputs": ["crate-closure"],
            "outputs": ["out"],
        }));
        manifest.products.insert("tests".to_owned(), tests.unwrap());
        let builds = Arc::new(BuildManager::new(
            BuildSettings {
                manifest: manifest.into(),
                checks: PathBuf::from("checks"),
                records: checkout.with_file_name("records"),
                cores: 4,
                class: Class::Land,
                // The shims only need a file to point at.
                ignite: checkout.join("Cargo.toml"),
                shims: checkout.with_file_name("shims"),
            },
            Arc::new(Compiler {
                started: started.clone(),
                checkout: checkout.clone(),
            }),
            Arc::new(GitCli {
                repo: checkout.clone(),
                remote: "origin".to_owned(),
            }),
            Arc::new(DirectoryTrees {
                db: Arc::new(Mutex::new(open())),
            }),
        ));
        let config = fixture.trees.config().clone();
        let trees = Trees::new(config, open(), fixture.clock.clone(), builds.clone());
        trees.adopt_checkout().unwrap();
        let pack = CloudPackConfig {
            dirs: vec!["out".to_owned()],
            repack_paths: vec!["core/**".to_owned(), "sim/**".to_owned()],
        };
        Repack::attach(
            &builds,
            &trees,
            format!("file://{}", checkout.with_file_name("mirror").display()),
            Vec::new(),
            BTreeMap::from([(KIND.to_owned(), pack)]),
        );
        Self {
            checkout,
            builds,
            started,
            _trees: trees,
            _fixture: fixture,
        }
    }

    fn commit(&self, message: &str) -> ignite_core::ids::Commit {
        git(&self.checkout, &["add", "--all"]);
        git(&self.checkout, &["commit", "--quiet", "-m", message]);
        refs::head(&self.checkout).unwrap()
    }

    /// Another landing adds `text` to `path`, the mirror gets the pack of its commit, and the
    /// branch is rebased onto it.
    fn tip_moves(&self, path: &str, text: &str) {
        let aside = self.checkout.with_file_name("staging");
        let aside_path = aside.to_str().unwrap();
        git(
            &self.checkout,
            &["worktree", "add", "--quiet", aside_path, "main"],
        );
        let appended = fs::read_to_string(aside.join(path)).unwrap_or_default() + text;
        write(&aside, path, &appended);
        git(&aside, &["add", "--all"]);
        git(&aside, &["commit", "--quiet", "-m", "landed"]);
        let tip = refs::head(&aside).unwrap();
        git(
            &self.checkout,
            &["worktree", "remove", "--force", aside_path],
        );
        let mirror = self.checkout.with_file_name("mirror");
        local_pack_kind(KIND, &mirror, &tip, &self.checkout, "out");
        let rebased = ignite_git::rebase::onto(&self.checkout, &tip).unwrap();
        assert!(matches!(rebased, Rebase::Clean { .. }), "{rebased:?}");
    }

    /// Builds the tests as a pass does.
    fn build(&self) {
        let tree = TreeId::new(CHECKOUT_TREE).unwrap();
        let result = self.builds.ensure(&tree, "tests", &[]);
        assert!(!matches!(result, BuildResult::Failed { .. }), "{result:?}");
    }

    fn started(&self) -> usize {
        self.started.load(Ordering::SeqCst)
    }
}

/// What a landing whose tip moves once, by `text` added to `path`, did in its two passes: the
/// builds that started, and whether the second pass kept what the first one built. The release
/// family reads the file, so both passes judge it. A second landing asks for its turn during the
/// first pass, and lands after the first landing.
fn two_passes(unpacked: bool, path: &'static str, text: &'static str) -> (usize, bool) {
    let checks = vec![("rel:smoke", vec![CORE, IGNITE_B, "c.txt"])];
    let mut world = Arc::try_unwrap(cloud_ignite_change_with(checks))
        .ok()
        .unwrap();
    world.hold("tree-02", "t.2", "local_b", &[(IGNITE_B, "theirs")]);
    let (waits, waiting) = mpsc::channel();
    let (landed, first_landed) = mpsc::channel::<()>();
    let first_landed = Mutex::new(first_landed);
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        let _ = waits.send(());
        let _ = first_landed.lock().unwrap().recv();
    });
    let world = Arc::new(world);
    let container = Arc::new(Container::new(unpacked));

    let second = Arc::new(Mutex::new(None));
    let (during, own, slot) = (world.clone(), container.clone(), second.clone());
    world.queue_hook(move || {
        own.build();
        assert_eq!(own.started(), 1);
        let lands = during.clone();
        let landing = std::thread::spawn(move || lands.land_as("tree-02", "local_b"));
        *slot.lock().unwrap() = Some(landing);
        // The second landing waits for its turn, which builds nothing.
        waiting.recv().unwrap();
        assert_eq!(own.started(), 1);
        during.git.land_other(&[("c.txt", "theirs")]);
        own.tip_moves(path, text);
    });
    let own = container.clone();
    world.queue_hook(move || own.build());

    let first = world.land_as("tree-01", "local_a");
    drop(landed);
    let second = second.lock().unwrap().take().unwrap().join().unwrap();

    assert_eq!(first.exit, Exit::Success, "{}", first.text);
    assert!(first.text.contains("in pass 2 ("), "{}", first.text);
    assert_eq!(second.exit, Exit::Success, "{}", second.text);
    // Both passes of the first landing and the one pass of the second judged the release family.
    assert_eq!(judged(&world).len(), 3);
    assert_eq!(world.git.pushes().len(), 2);
    let kept = container.checkout.join("out/own-1").exists();
    (container.started(), kept)
}

/// A pack of the new tip reached the mirror during the first pass. The second pass took it, forgot
/// what the first one had built and ran the same build again.
#[test]
fn a_tip_move_outside_the_builds_inputs_builds_nothing_again() {
    for unpacked in [true, false] {
        assert_eq!(
            two_passes(unpacked, "c.txt", "theirs"),
            (1, true),
            "{unpacked}"
        );
    }
}

/// `sim` depends on `core`, which the branch edits, so a pack of the new tip saves nothing: with
/// it, every crate compiled again. The changed manifest is still built.
#[test]
fn a_changed_input_builds_again_on_top_of_the_first_passs_build() {
    for unpacked in [true, false] {
        let passes = two_passes(unpacked, "sim/Cargo.toml", "\n# theirs\n");
        assert_eq!(passes, (2, true), "{unpacked}");
    }
}
