//! Areas for scoring and validation of input declarations.

use super::{
    BTreeMap, CrateGraph, InputError, InputPattern, Manifest, closure, closure_lib, fmt,
    input_error, is_within, match_path,
};

/// What scores and admission group changes by. The workspace package that holds a path, or
/// outside every package the path's second-level directory (or its first-level directory, or
/// the file itself, for a path that is not that deep).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Area {
    Package(String),
    Directory(String),
}

impl fmt::Display for Area {
    /// A package prints as its name and a directory with a trailing `/`, so the two never meet.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Area::Package(name) => f.write_str(name),
            Area::Directory(dir) => write!(f, "{dir}/"),
        }
    }
}

/// The area that holds `path`, relative to the checkout's root.
pub fn area(path: &str, graph: &CrateGraph) -> Area {
    let package = graph
        .packages
        .iter()
        .filter(|p| !p.dir.is_empty() && is_within(path, &p.dir))
        .max_by_key(|p| p.dir.len());
    if let Some(package) = package {
        return Area::Package(package.name.clone());
    }
    Area::Directory(directory_area(path))
}

/// The area name of a path outside every package: its first two directories, or its first
/// directory when it is directly inside one, or the file's own name when it is at the top.
/// Admission and scores both group by this, so they agree on every path.
pub fn directory_area(path: &str) -> String {
    let segments: Vec<&str> = path.split('/').collect();
    let depth = if segments.len() > 2 { 2 } else { 1 };
    segments[..depth].join("/")
}

/// One problem `lint` found: the manifest key and the pattern at fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LintFinding {
    /// Such as `family.rust.inputs[1]`.
    pub key: String,
    pub error: InputError,
}

impl fmt::Display for LintFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.key, self.error)
    }
}

/// Every pattern in `manifest` that matches no tracked file, every `crate:` that names no
/// workspace package, and every key of a family's `package_inputs` that names no workspace
/// package, in the order of the manifest's keys.
pub fn lint(manifest: &Manifest, graph: &CrateGraph, tracked: &[String]) -> Vec<LintFinding> {
    // Each list by its key, with the package a `package_inputs` list is for.
    let mut lists: BTreeMap<String, (Option<&str>, &[InputPattern])> = BTreeMap::new();
    for (name, declared) in &manifest.families {
        let family = &declared.family;
        lists.insert(format!("family.{name}.inputs"), (None, &family.inputs));
        for (package, patterns) in &family.package_inputs {
            let key = format!("family.{name}.package_inputs.{package}");
            lists.insert(key, (Some(package), patterns));
        }
    }
    for (name, product) in &manifest.products {
        lists.insert(format!("product.{name}.inputs"), (None, &product.inputs));
    }
    let mut findings = Vec::new();
    for (key, (package, patterns)) in lists {
        if let Some(package) = package
            && graph.package(package).is_none()
        {
            findings.push(LintFinding {
                key: key.clone(),
                error: input_error(package, "names no workspace package"),
            });
        }
        for (index, pattern) in patterns.iter().enumerate() {
            let checked = match pattern {
                InputPattern::Path(text) => match_path(text, tracked).map(drop),
                InputPattern::Crate(package) => closure(package, graph).map(drop),
                InputPattern::CrateLib(package) | InputPattern::CrateBuild(package) => {
                    closure_lib(package, graph).map(drop)
                }
                InputPattern::CrateClosure => Ok(()),
            };
            if let Err(error) = checked {
                findings.push(LintFinding {
                    key: format!("{key}[{index}]"),
                    error,
                });
            }
        }
    }
    findings
}
