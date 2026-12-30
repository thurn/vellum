//! A build product the checks of a family need.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::InputPattern;

/// A `[product.<name>]` table.
#[allow(clippy::struct_excessive_bools)] // Each is an independent key of the table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// The build command; `{packages}` stands for the packages the caller needs.
    pub build: String,
    /// The directory the command runs in, relative to the checkout's root.
    pub dir: Option<String>,
    pub inputs: Vec<InputPattern>,
    /// The build compiles no unit test module, so the `crate-lib:` patterns of `inputs` leave
    /// them out too ([`InputPattern::CrateBuild`]), and an edit to one keeps the product.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_test_modules: bool,
    /// Paths in `inputs` keyed by the crates that read them. A package build hashes
    /// these paths only when a reader is in its dependency closure.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub compile_inputs: BTreeMap<String, Vec<String>>,
    /// The directories the command writes, which a build tree keeps between tickets. The first
    /// holds the compiled crates that the next build reuses.
    pub outputs: Vec<String>,
    /// The directories of `outputs` that a check reads when it uses the finished product. The
    /// others hold only what the compiler reuses, so another product may write them while such a
    /// check runs. Every directory of `outputs`, when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used_outputs: Vec<String>,
    /// The programs a check runs from this product, each by its path in the checkout and without
    /// Windows's `.exe`. Ignite copies them into a snapshot when a build ends, and a check that
    /// needs the product runs them from there (`IGNITE_PROGRAMS`), so other builds may replace
    /// the files in `used_outputs` meanwhile. Empty for a product whose checks read its live
    /// directories.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub programs: Vec<String>,
    /// Where landing, tip and idle checks may reuse a verified snapshot of the programs.
    #[serde(default, skip_serializing_if = "ProgramScope::is_tree")]
    pub program_scope: ProgramScope,
    /// A product whose verified snapshot also supplies these programs. The manifest
    /// promises the same features and profile for both commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programs_from: Option<String>,
    /// Program product to Cargo package whose integration tests build the same executable.
    /// The repository guarantees that the features and profile match. Only a program actually
    /// replaced by a successful test build can supply a snapshot of the named product.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub test_programs: BTreeMap<String, String>,
    /// The command wraps Cargo with its default features and keeps each selected
    /// package's outputs independently. A later build may omit current packages.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reuse_packages: bool,
    /// A product with only path inputs that still writes compiled build outputs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compiles: bool,
    /// The build command rereads the file `IGNITE_CORES_FILE` names while it runs and starts
    /// more threads as its grant grows, as `grows` on a family.
    #[serde(default)]
    pub grows: bool,
    /// Workspace packages a build of the whole workspace leaves out: with no packages named,
    /// `{packages}` stands for `--workspace --exclude <package>` for each. Products and families
    /// that select the same set of packages build with the same Cargo features, so they reuse
    /// each other's compiled crates instead of rebuilding them.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// The most disk space, in decimal gigabytes, that a build adds when none of its outputs
    /// exist. It caps what a machine that has not measured the product reserves for a build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cold_gb: Option<u32>,
    /// The most disk space, in decimal gigabytes, that a build adds over the compiled crates it
    /// reuses. Those crates often share a directory with other products' files, whose size says
    /// nothing about this build. It caps the reservation as `cold_gb` does for a cold build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warm_gb: Option<u32>,
    /// When a tip round's listings build this product, among the builds that write the same
    /// directories: a listing first waits for the other families whose products all have a
    /// lower turn to build theirs. Zero, the default, waits for none. Give a long build that
    /// few checks wait for a later turn than a build that many do. Landings ignore it.
    #[serde(default, skip_serializing_if = "is_first_turn")]
    pub round_turn: u32,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes a reference.
fn is_first_turn(turn: &u32) -> bool {
    *turn == 0
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramScope {
    #[default]
    Tree,
    /// Checks only need the programs, which can run from another checkout on the same machine.
    Machine,
}

impl ProgramScope {
    fn is_tree(&self) -> bool {
        *self == Self::Tree
    }
}

impl Product {
    pub fn uses_build_slot(&self) -> bool {
        !self.outputs.is_empty()
            && (self.compiles
                || self.inputs.iter().any(|input| {
                    matches!(
                        input,
                        InputPattern::Crate(_)
                            | InputPattern::CrateLib(_)
                            | InputPattern::CrateBuild(_)
                            | InputPattern::CrateClosure
                    )
                }))
    }

    /// The directories a check that uses this product reads.
    pub fn read_outputs(&self) -> &[String] {
        if self.used_outputs.is_empty() {
            &self.outputs
        } else {
            &self.used_outputs
        }
    }

    /// The directory whose compiled crates a build reuses: the first of `outputs`. A build that
    /// finds it filled compiles only what changed, even when the finished programs are missing.
    pub fn reused_output(&self) -> Option<&str> {
        self.outputs.first().map(String::as_str)
    }

    /// Applies `skips_test_modules` to `inputs`.
    pub(super) fn narrow_inputs(&mut self) {
        if !self.skips_test_modules {
            return;
        }
        for input in &mut self.inputs {
            if let InputPattern::CrateLib(package) = input {
                *input = InputPattern::CrateBuild(std::mem::take(package));
            }
        }
    }

    /// The field at fault and what is wrong with it.
    pub(super) fn check_outputs(&self) -> Result<(), (&'static str, String)> {
        if self.skips_test_modules
            && !self.inputs.iter().any(|input| {
                matches!(
                    input,
                    InputPattern::CrateLib(_) | InputPattern::CrateBuild(_)
                )
            })
        {
            return Err((
                "skips_test_modules",
                "requires a crate-lib: input".to_owned(),
            ));
        }
        if !self.compile_inputs.is_empty()
            && (!self.inputs.contains(&InputPattern::CrateClosure)
                || !self
                    .build
                    .split_whitespace()
                    .any(|word| word == "{packages}"))
        {
            return Err((
                "compile_inputs",
                "requires crate-closure and {packages}".to_owned(),
            ));
        }
        if self
            .compile_inputs
            .values()
            .flatten()
            .any(|path| !self.inputs.contains(&InputPattern::Path(path.clone())))
        {
            return Err((
                "compile_inputs",
                "must name path patterns in inputs".to_owned(),
            ));
        }
        if self.outputs.is_empty() {
            return Err(("outputs", "names no directory".to_owned()));
        }
        if !self.programs.is_empty() && self.build.split_whitespace().any(|w| w == "{packages}") {
            // One name stands for the product's newest snapshot, whatever packages were asked for.
            return Err(("programs", "cannot be used with `{packages}`".to_owned()));
        }
        if self.program_scope == ProgramScope::Machine
            && (!self.uses_build_slot() || self.programs.is_empty())
        {
            return Err((
                "program_scope",
                "machine scope requires a compiling product with programs".to_owned(),
            ));
        }
        let read = |program: &String| {
            let path = std::path::Path::new(program);
            path.components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
                && self.read_outputs().iter().any(|dir| path.starts_with(dir))
        };
        if let Some(program) = self.programs.iter().find(|program| !read(program)) {
            let message = format!("{program:?} is not in a directory that checks read");
            return Err(("programs", message));
        }
        match self
            .used_outputs
            .iter()
            .find(|dir| !self.outputs.contains(dir))
        {
            Some(dir) => Err(("used_outputs", format!("{dir:?} is not one of `outputs`"))),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::manifest::Manifest;

    fn inputs(product: &str) -> Result<Vec<String>, String> {
        let text = format!("[product.p]\nbuild = \"b\"\noutputs = [\"out\"]\n{product}");
        Manifest::from_files(&[("p.toml".into(), text)])
            .map(|m| {
                m.products["p"]
                    .inputs
                    .iter()
                    .cloned()
                    .map(String::from)
                    .collect()
            })
            .map_err(|e| e.key)
    }

    #[test]
    fn skips_test_modules_narrows_only_crate_lib_inputs() {
        let named = r#"inputs = ["crate-lib:a", "crate:b", "crate-closure", "src"]"#;
        assert_eq!(
            inputs(named).unwrap(),
            ["crate-lib:a", "crate:b", "crate-closure", "src"]
        );
        assert_eq!(
            inputs(&format!("skips_test_modules = true\n{named}")).unwrap(),
            ["crate-build:a", "crate:b", "crate-closure", "src"]
        );
        assert_eq!(
            inputs("skips_test_modules = true\ninputs = [\"src\"]").unwrap_err(),
            "product.p.skips_test_modules"
        );
    }
}
