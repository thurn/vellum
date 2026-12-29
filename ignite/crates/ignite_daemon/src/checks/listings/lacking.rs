//! Which checks a tree does not have, so that a landing comparing its failures with `staging`
//! can tell a check its change adds from one to run there.

use std::collections::BTreeSet;
use std::fs;

use ignite_core::manifest::{Family, Kind};

use super::selected::Groups;
use crate::checks::{CheckName, Checks, Context, OpenTree, Prepared, RunOptions};
use crate::checks::{adapters, base_env, execute};

/// Whether `names`, a listing of `family`, holds every name the listing printed. One that had a
/// name refused gets a `<family>:listing` check in its place.
fn complete(family: &str, names: &BTreeSet<&CheckName>) -> bool {
    let refused = format!("{family}:listing");
    !names.iter().any(|check| check.as_str() == refused)
}

/// Whether a family's listing says which checks a tree has. An exploration family lists none
/// of the checks it runs, and a commit-scheduled one names each check after its own commit.
fn inventories(family: &Family) -> bool {
    family.kind == Kind::Regression && !family.schedule_commit
}

impl Checks {
    /// Those of `checks` that `tree` lacks, as far as listings that build no product can say:
    /// a family's `list_names`, or else its `list_groups`, which lacks a check when it lacks the
    /// check's group. A command that fails leaves its family's checks unanswered.
    ///
    /// A landing that failed three scenarios of cards it added looked for them on `staging` by
    /// listing the whole family there, because the group index did not name the new cards: 2,432
    /// CPU seconds, after building the program that the listing runs.
    pub(crate) fn lacking(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> BTreeSet<CheckName> {
        let mut lacking = BTreeSet::new();
        for (name, family) in self.families().filter(|(_, f)| inventories(f)) {
            let asked: Vec<&CheckName> = checks.iter().filter(|c| c.family() == name).collect();
            if asked.is_empty() {
                continue;
            }
            let command = match &family.list_names {
                Some(names) => adapters::words(names),
                None if !family.list_groups.is_empty() => family.list_groups.clone(),
                None => continue,
            };
            let (result, _) = self.launch(
                ctx,
                tree,
                name,
                family,
                execute::LIST,
                command,
                &tree.path,
                base_env(ctx),
                options,
            );
            if result.exit != Some(0) {
                continue;
            }
            let Ok(output) = fs::read_to_string(&result.output) else {
                continue;
            };
            if family.list_names.is_some() {
                let listed = adapters::jsonl_list(&output, name);
                // An empty inventory is more likely a broken listing than a family with none.
                let names: BTreeSet<&CheckName> = listed.iter().map(|l| &l.check).collect();
                if !names.is_empty() && complete(name, &names) {
                    let absent = asked.into_iter().filter(|c| !names.contains(c));
                    lacking.extend(absent.cloned());
                }
            } else if let Ok(groups) = serde_json::from_str::<Groups>(&output) {
                lacking.extend(asked.into_iter().filter(|c| groups.lacks(c)).cloned());
            }
        }
        lacking
    }

    /// Those of `checks` that `prepared`, the listings made to run them, do not name. A listing
    /// whose command names a `{stage}` may hold only part of its family, so it says nothing.
    pub(crate) fn unlisted_by(
        &self,
        prepared: &[Prepared],
        checks: &[CheckName],
    ) -> BTreeSet<CheckName> {
        let whole = |name: &str| {
            self.families().any(|(family_name, family)| {
                family_name == name
                    && inventories(family)
                    && !family
                        .list
                        .as_deref()
                        .is_some_and(|l| l.contains("{stage}"))
            })
        };
        let mut unlisted = BTreeSet::new();
        for listed in prepared.iter().filter(|p| whole(&p.family)) {
            let named: BTreeSet<&CheckName> = (listed.keyed.iter().map(|k| &k.listed.check))
                .chain(listed.broken.iter().map(|f| &f.check))
                .collect();
            if complete(&listed.family, &named) {
                let absent = checks
                    .iter()
                    .filter(|c| c.family() == listed.family && !named.contains(c));
                unlisted.extend(absent.cloned());
            }
        }
        unlisted
    }
}
