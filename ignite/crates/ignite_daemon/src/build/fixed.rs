//! A product whose Cargo test command names its packages itself can find its binaries already
//! made by another product's test build of the same directories.
//!
//! Two such products share an output directory, so the second build waited for the first, took
//! the directory for itself, which also waits for every command reading it, and then ran a Cargo
//! that compiled nothing. In the 27 hours to 12:38 AM Pacific on December 26, 2026, landings
//! made 106 builds of the smaller product, and 71 of them compiled nothing within 15 minutes of
//! the larger build in the same tree.
//!
//! A build answers for another product only when every one of these holds:
//!
//! - Both commands use the same Cargo test runner in the same directory, with the same outputs
//!   and no option that could choose another profile, target or feature.
//! - The larger command makes every test target of its packages, which include the smaller one's.
//! - Cargo resolves the same features for the smaller selection.
//! - Everything the smaller product reads is an input of the larger build, whose input hash is
//!   current and whose outputs are intact.

use std::fs;

use ignite_core::ids::TreeId;
use ignite_core::inputs::is_within;
use ignite_core::manifest::{InputPattern, Product};

use super::{BuildManager, PACKAGES, Plan, coverage, lock};

/// The runner of a Cargo test build and the packages its command names.
#[derive(Debug, PartialEq, Eq)]
struct Selection {
    runner: Runner,
    packages: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runner {
    Test,
    Nextest,
}

fn runner<'a>(words: &'a [&'a str]) -> Option<(Runner, &'a [&'a str])> {
    match words {
        ["cargo", "test", args @ ..] => Some((Runner::Test, args)),
        ["cargo", "nextest", "run", args @ ..] => Some((Runner::Nextest, args)),
        _ => None,
    }
}

/// What `build` selects, when it compiles only test targets of packages it names. `None` for a
/// command with any other word, such as `--release` or `--features`.
fn selection(build: &str) -> Option<Selection> {
    let words: Vec<_> = build.split_whitespace().collect();
    let (runner, args) = runner(&words)?;
    let (mut packages, mut no_run, mut targets) = (Vec::new(), false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "-p" | "--package" => packages.push((*args.next()?).to_owned()),
            "--no-run" => no_run = true,
            "--locked" | "--cargo-quiet" => {}
            "--lib" | "--bins" | "--tests" => targets = true,
            "--bin" | "--test" => {
                args.next()?;
                targets = true;
            }
            _ => return None,
        }
    }
    packages.sort();
    packages.dedup();
    // Without a target option Cargo also builds examples, which `--tests` leaves out.
    (no_run && targets && !packages.is_empty()).then_some(Selection { runner, packages })
}

/// Whether `other` builds every test target of the packages a request names, where `product`
/// builds those of `wanted`.
fn could_cover(other: &Product, product: &Product, wanted: &Selection) -> bool {
    let words: Vec<_> = other.build.split_whitespace().collect();
    words.contains(&PACKAGES)
        && coverage::test_build(&other.build)
        && runner(&words).is_some_and(|(runner, _)| runner == wanted.runner)
        && other.dir == product.dir
        && other.outputs == product.outputs
        && other.inputs.contains(&InputPattern::CrateClosure)
        && !wanted.packages.iter().any(|p| other.exclude.contains(p))
}

impl BuildManager {
    /// Whether the command of `product` builds only test targets of packages it names itself.
    pub(super) fn names_its_packages(&self, tree: &TreeId, product: &str) -> bool {
        self.manifest(tree).is_ok_and(|manifest| {
            let declared = manifest.products.get(product);
            declared.is_some_and(|product| selection(&product.build).is_some())
        })
    }

    /// Whether another product's test build in the tree already made what `plan` would build.
    pub(super) fn covered_by_other_product(&self, plan: &Plan) -> bool {
        if plan.measurement.is_some()
            || plan.product.outputs.is_empty()
            || !plan.product.programs.is_empty()
        {
            return false;
        }
        let Some(wanted) = selection(&plan.product.build) else {
            return false;
        };
        let Ok(manifest) = self.manifest(&plan.request.tree) else {
            return false;
        };
        manifest
            .products
            .iter()
            .filter(|(_, other)| could_cover(other, &plan.product, &wanted))
            .any(|(name, _)| self.holds_tests_of(plan, name, &wanted.packages))
    }

    /// Whether the tree holds current and intact test binaries of `packages` from `product`,
    /// built from everything `plan` reads.
    fn holds_tests_of(&self, plan: &Plan, product: &str, packages: &[String]) -> bool {
        let tree = &plan.request.tree;
        {
            let state = lock(&self.state);
            let failed = state.failed.get(&plan.request);
            // Planning reads the tree, so ask first whether the product was built there at all.
            if failed.is_some_and(|(hash, _)| *hash == plan.hash)
                || !state
                    .held
                    .keys()
                    .any(|held| held.tree == *tree && held.product == product)
            {
                return false;
            }
        }
        let Ok(same) = self.plan(tree, product, packages) else {
            return false;
        };
        same.request.packages == packages
            && same.cargo_state == plan.cargo_state
            && plan
                .reads
                .iter()
                .all(|path| same.reads.iter().any(|dir| is_within(path, dir)))
            && self.tests_every_target(&same)
            && self.equivalent_features(&same)
            && self.outputs_intact(&same)
            && (self.whole_current(tree, product)
                || self.is_current(&same)
                || self.covered_by_packages(&same, packages))
    }

    /// Whether Cargo's `--tests` makes the test binary of every library and program of `plan`'s
    /// packages. It leaves out a target whose manifest says `test = false`, which `--lib` and
    /// `--bin` still build.
    fn tests_every_target(&self, plan: &Plan) -> bool {
        let state = lock(&self.state);
        let Some(graph) = state.graphs.get(&plan.cargo_state) else {
            return false;
        };
        plan.request.packages.iter().all(|name| {
            let package = graph.packages.iter().find(|p| p.name == *name);
            package.is_some_and(|package| {
                fs::read_to_string(plan.path.join(&package.dir).join("Cargo.toml")).is_ok_and(
                    |manifest| {
                        let compact: String =
                            manifest.split_whitespace().collect::<Vec<_>>().concat();
                        !compact.contains("test=false")
                    },
                )
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_test_build_of_named_packages_and_targets_has_a_selection() {
        let command = "cargo nextest run --no-run --locked --cargo-quiet -p b -p a --lib --bin b";
        let expected = Selection {
            runner: Runner::Nextest,
            packages: vec!["a".to_owned(), "b".to_owned()],
        };
        assert_eq!(selection(command), Some(expected));
        for other in [
            "cargo test --no-run -p a",
            "cargo test --no-run --lib",
            "cargo test -p a --lib",
            "cargo test --no-run {packages} --tests",
            "cargo test --no-run --release -p a --lib",
            "cargo test --no-run --profile ci -p a --lib",
            "cargo test --no-run --target wasm32-wasip1 -p a --lib",
            "cargo test --no-run --features fast -p a --lib",
            "cargo test --no-run --target-dir other -p a --lib",
            "cargo build --no-run -p a --lib",
        ] {
            assert_eq!(selection(other), None, "{other}");
        }
    }
}
