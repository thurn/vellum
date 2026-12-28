//! The kinds of inputs a check can name.

use serde::{Deserialize, Serialize};

/// One entry of an `inputs` list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum InputPattern {
    /// A file, a directory or a glob, relative to the checkout's root.
    Path(String),
    /// `crate:<package>`: the package with every workspace package it depends on.
    Crate(String),
    /// `crate-lib:<package>`: the package with every non-dev workspace package it depends on,
    /// excluding `tests/`, `benches/` and `examples/`.
    CrateLib(String),
    /// `crate-build:<package>`: `crate-lib:<package>` without each package's unit test modules,
    /// for a build that makes no test target. A product asks for it with `skips_test_modules`.
    CrateBuild(String),
    /// `crate-closure`: the same as `crate:<package>`, computed per test from the package that
    /// holds it.
    CrateClosure,
}

impl From<String> for InputPattern {
    fn from(text: String) -> Self {
        if text == "crate-closure" {
            InputPattern::CrateClosure
        } else if let Some(package) = text.strip_prefix("crate:") {
            InputPattern::Crate(package.to_owned())
        } else if let Some(package) = text.strip_prefix("crate-lib:") {
            InputPattern::CrateLib(package.to_owned())
        } else if let Some(package) = text.strip_prefix("crate-build:") {
            InputPattern::CrateBuild(package.to_owned())
        } else {
            InputPattern::Path(text)
        }
    }
}

impl From<InputPattern> for String {
    fn from(pattern: InputPattern) -> String {
        match pattern {
            InputPattern::Path(path) => path,
            InputPattern::Crate(package) => format!("crate:{package}"),
            InputPattern::CrateLib(package) => format!("crate-lib:{package}"),
            InputPattern::CrateBuild(package) => format!("crate-build:{package}"),
            InputPattern::CrateClosure => "crate-closure".to_owned(),
        }
    }
}

fn invalid_listing_path(pattern: &str) -> bool {
    pattern.trim().is_empty()
        || pattern.starts_with('/')
        || pattern.contains([':', '\\'])
        || pattern.split('/').any(|part| matches!(part, "." | ".."))
        || pattern == "crate-closure"
}

/// Checks the three input declarations that can narrow a listing.
pub(super) fn check_inputs(family: &super::Family) -> Result<(), (String, String)> {
    let fail = |field: &str, message: &str| Err((field.to_owned(), message.to_owned()));
    if family.inputs.is_empty() {
        return fail("inputs", "must name what the checks read");
    }
    for (package, patterns) in &family.package_inputs {
        let field = format!("package_inputs.{package}");
        if patterns.is_empty() {
            return fail(&field, "must name what the package's checks read");
        }
        // `crate-closure` already starts from the package that holds each check, so it belongs
        // in `inputs`, where it covers every package.
        if patterns.contains(&InputPattern::CrateClosure) {
            return fail(&field, "crate-closure belongs in the family's inputs");
        }
    }
    if !family.list_groups.is_empty()
        && (family.adapter != super::Adapter::Jsonl
            || family.machine_relative
            || family.list_groups[0].trim().is_empty())
    {
        return fail(
            "list_groups",
            "requires a command and a portable JSONL listing",
        );
    }
    if !family.gate_list_paths.is_empty()
        && (family.adapter != super::Adapter::Jsonl
            || family.machine_relative
            || family
                .gate_list_paths
                .iter()
                .any(|p| invalid_listing_path(p)))
    {
        return fail(
            "gate_list_paths",
            "requires a portable JSONL listing with repository paths",
        );
    }
    if family.list_inputs.iter().any(|p| invalid_listing_path(p)) {
        return fail("list_inputs", "use repository-relative paths or globs");
    }
    if family.list_inputs_complete
        && (family.list_inputs.is_empty()
            || family.adapter != super::Adapter::Jsonl
            || family.machine_relative
            || !family.digest_inputs.is_empty())
    {
        return fail(
            "list_inputs_complete",
            "requires list_inputs and a portable JSONL listing without digest_inputs",
        );
    }
    if family.digest_inputs.contains(&InputPattern::CrateClosure) {
        return fail(
            "digest_inputs",
            "crate-closure belongs in the family's inputs",
        );
    }
    super::names::check(family).or_else(|(field, why)| fail(field, why))?;
    if !family.check_inputs.is_empty() {
        if family.adapter != super::Adapter::Jsonl {
            return fail("check_inputs", "requires adapter = \"jsonl\"");
        }
        let not_paths = family
            .check_inputs
            .iter()
            .any(|text| !matches!(InputPattern::from(text.clone()), InputPattern::Path(_)));
        if not_paths {
            return fail("check_inputs", "names paths, not crates");
        }
    }
    Ok(())
}
