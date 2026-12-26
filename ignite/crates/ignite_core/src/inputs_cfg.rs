//! Dependencies that a build leaves out by setting a `cfg` of its own.
//!
//! A package can keep a dependency under `[target.'cfg(not(<name>))'.dependencies]`, so that a
//! build given `--cfg=<name>` does not compile it. Such a build reads nothing of that
//! dependency, so the checks of a family whose build sets the `cfg` (`build_cfg` in the
//! manifest) must not hash it either: an edit to it would run them again to learn nothing.
//!
//! Only that one form counts. A dependency the package also has without the condition, or under
//! any other, stays in the graph, which can only make a check run more often.

use std::collections::BTreeMap;

use super::{CrateGraph, MetadataDependency, relative};

/// A dependency that builds with one `cfg` leave out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The name in `cfg(not(<name>))`.
    pub cfg: String,
    /// The directory of the package that has the dependency.
    pub dir: String,
    /// The dependency's directory.
    pub dep_dir: String,
}

/// The name in a dependency's `cfg(not(<name>))` target, or `None` for any other target.
fn left_out_by(target: Option<&str>) -> Option<&str> {
    let name = target?.strip_prefix("cfg(not(")?.strip_suffix("))")?;
    let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    (plain && !name.is_empty()).then_some(name)
}

/// The path dependencies of the package in `dir` that it has only under one `cfg(not(<name>))`.
pub(super) fn left_out(
    dir: &str,
    dependencies: &[MetadataDependency],
    checkout: &str,
) -> Vec<LeftOut> {
    let mut found: BTreeMap<String, Option<&str>> = BTreeMap::new();
    for dependency in dependencies {
        let Some(path) = dependency.path.as_deref() else {
            continue;
        };
        let Ok(dep_dir) = relative(path, checkout) else {
            continue;
        };
        let cfg = left_out_by(dependency.target.as_deref());
        found
            .entry(dep_dir)
            .and_modify(|known| *known = known.filter(|known| Some(*known) == cfg))
            .or_insert(cfg);
    }
    found
        .into_iter()
        .filter_map(|(dep_dir, cfg)| {
            Some(LeftOut {
                cfg: cfg?.to_owned(),
                dir: dir.to_owned(),
                dep_dir,
            })
        })
        .collect()
}

impl CrateGraph {
    /// The graph as a build that sets `--cfg=<cfg>` sees it.
    #[must_use]
    pub fn under_cfg(&self, cfg: &str) -> CrateGraph {
        let mut graph = self.clone();
        for package in &mut graph.packages {
            let compiled = |dep_dir: &String| {
                !self.left_out.iter().any(|left| {
                    left.cfg == cfg && left.dir == package.dir && left.dep_dir == *dep_dir
                })
            };
            package.dep_dirs.retain(compiled);
            package.runtime_dep_dirs.retain(compiled);
        }
        graph
    }
}

#[cfg(test)]
mod tests {
    use super::super::closure;
    use super::*;

    /// `registry` lists `set` only in builds without `lint`, and `named` both ways.
    const METADATA: &str = r#"{
      "packages": [
        {"name": "registry", "manifest_path": "/repo/registry/Cargo.toml", "dependencies": [
          {"name": "vocab", "kind": null, "path": "/repo/vocab", "target": null},
          {"name": "set", "kind": null, "path": "/repo/set", "target": "cfg(not(lint))"},
          {"name": "named", "kind": null, "path": "/repo/named", "target": "cfg(not(lint))"},
          {"name": "named", "kind": null, "path": "/repo/named", "target": null},
          {"name": "unix", "kind": null, "path": "/repo/unix", "target": "cfg(unix)"}
        ]},
        {"name": "above", "manifest_path": "/repo/above/Cargo.toml", "dependencies": [
          {"name": "registry", "kind": null, "path": "/repo/registry"}
        ]},
        {"name": "vocab", "manifest_path": "/repo/vocab/Cargo.toml", "dependencies": []},
        {"name": "set", "manifest_path": "/repo/set/Cargo.toml", "dependencies": []},
        {"name": "named", "manifest_path": "/repo/named/Cargo.toml", "dependencies": []},
        {"name": "unix", "manifest_path": "/repo/unix/Cargo.toml", "dependencies": []}
      ],
      "workspace_root": "/repo"
    }"#;

    #[test]
    fn a_build_with_the_cfg_leaves_out_only_dependencies_under_its_negation() {
        let mut graph = CrateGraph::default();
        graph.add_workspace(METADATA, "/repo").unwrap();
        let every = ["above", "named", "registry", "set", "unix", "vocab"];
        assert_eq!(closure("above", &graph).unwrap(), every);
        assert_eq!(closure("above", &graph.under_cfg("other")).unwrap(), every);
        assert_eq!(
            closure("above", &graph.under_cfg("lint")).unwrap(),
            ["above", "named", "registry", "unix", "vocab"]
        );
    }
}
