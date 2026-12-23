//! A build product the checks of a family need.

use serde::{Deserialize, Serialize};

use super::InputPattern;

/// A `[product.<name>]` table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// The build command; `{packages}` stands for the packages the caller needs.
    pub build: String,
    /// The directory the command runs in, relative to the checkout's root.
    pub dir: Option<String>,
    pub inputs: Vec<InputPattern>,
    /// The directories the command writes, which a build tree keeps between tickets.
    pub outputs: Vec<String>,
    /// The directories of `outputs` that a check reads when it uses the finished product. The
    /// others hold only what the compiler reuses, so another product may write them while such a
    /// check runs. Every directory of `outputs`, when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used_outputs: Vec<String>,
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

    /// The field at fault and what is wrong with it.
    pub(super) fn check_outputs(&self) -> Result<(), (&'static str, String)> {
        if self.outputs.is_empty() {
            return Err(("outputs", "names no directory".to_owned()));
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
