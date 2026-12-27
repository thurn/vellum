//! A listed check can move to a new name. Keep its source signature
//! separate from the hash that controls result reuse.
use super::{Checks, OpenTree};
use crate::checks::Listed;
use ignite_core::protocol::hub::retired::{self, Page};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::time::Timestamp;

pub(super) fn allowed(
    ctx: &super::Context,
    engine: &Checks,
    name: &str,
    listing: &super::Listing,
    options: &super::RunOptions,
    run: &mut super::CheckRun,
) -> bool {
    if ctx.config.family_shares()
        && matches!(
            options.stage,
            ignite_core::protocol::hub::RunStage::Gate
                | ignite_core::protocol::hub::RunStage::TipBefore
                | ignite_core::protocol::hub::RunStage::TipAfter
        )
        && let Err(reason) = check(ctx, engine, name, &listing.checks)
    {
        let id = ignite_core::protocol::hub::retired::hash(&reason);
        let output = engine.settings.outputs.join(format!("retirement-{id}.txt"));
        let _ = std::fs::create_dir_all(&engine.settings.outputs)
            .and_then(|()| std::fs::write(&output, &reason));
        run.incomplete_families.push((name.to_owned(), output));
        return false;
    }
    true
}

/// How long a cloud landing uses a family's ledger before it reads it again, in seconds.
const LEDGER_KEPT_S: f64 = 600.0;

/// The ledgers a cloud session has read, by family, with when. Every pass of a landing checks
/// every family it lists, and each ledger took a request of its own to a hub that is about a
/// second away. A deletion confirmed since the read is missed for [`LEDGER_KEPT_S`] at most, as
/// it is by a landing that listed just before. A machine near the hub always asks.
#[derive(Default)]
pub(in crate::checks) struct Ledgers(Mutex<HashMap<String, (Timestamp, Arc<Page>)>>);

impl Ledgers {
    fn of(
        &self,
        ctx: &super::Context,
        engine: &Checks,
        family: &str,
    ) -> ignite_core::traits::Result<Arc<Page>> {
        let distant = ctx.hub.is_distant();
        let now = ctx.clock.now();
        if distant
            && let Some((read, ledger)) = self.kept().get(family)
            && now.seconds_since(*read) < LEDGER_KEPT_S
        {
            return Ok(Arc::clone(ledger));
        }
        let ledger = Arc::new(engine.history.retired(family)?);
        if distant {
            self.kept()
                .insert(family.to_owned(), (now, Arc::clone(&ledger)));
        }
        Ok(ledger)
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Timestamp, Arc<Page>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(in crate::checks) fn check(
    ctx: &super::Context,
    engine: &Checks,
    family: &str,
    listed: &[Arc<Listed>],
) -> Result<(), String> {
    let ledger = engine
        .ledgers
        .of(ctx, engine, family)
        .map_err(|e| format!("Could not verify the retirement ledger for {family}. {e}"))?;
    guard(&ledger, listed)
}

fn guard(ledger: &Page, listed: &[Arc<Listed>]) -> Result<(), String> {
    if ledger.names.is_empty() && ledger.signatures.is_empty() {
        return Ok(());
    }
    for item in listed {
        if ledger.names.contains(item.check.as_str())
            || retired::signatures(
                item.location.as_deref(),
                item.digest.as_deref(),
                &item.inputs,
            )
            .iter()
            .any(|key| ledger.signatures.contains(key))
        {
            return Err(format!(
                "{} matches a confirmed deletion. Remove the returned test or replace it with distinct behavioral coverage.",
                item.check
            ));
        }
    }
    Ok(())
}

/// Index each package once when nextest creates a new listing. Never
/// guess between two functions with the same name in different modules.
pub(in crate::checks) fn identify(tree: &OpenTree, listed: &mut [Listed]) {
    let mut packages = HashMap::<String, HashSet<String>>::new();
    for item in listed.iter() {
        if let (Some(package), Some(t)) = (&item.package, &item.target) {
            packages
                .entry(package.clone())
                .or_default()
                .insert(leaf(&t.test).into());
        }
    }
    let mut found = HashMap::<(String, String), Option<String>>::new();
    for package in &tree.graph.packages {
        let Some(wanted) = packages.get(&package.name) else {
            continue;
        };
        for path in tree.tracked.iter().filter(|path| {
            std::path::Path::new(path)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
                && package.contains_path(path)
        }) {
            let Ok(text) = std::fs::read_to_string(tree.path.join(path)) else {
                continue;
            };
            for (name, signature) in functions(&text, wanted) {
                found
                    .entry((package.name.clone(), name))
                    .and_modify(|seen| *seen = None)
                    .or_insert(Some(signature));
            }
        }
    }
    for item in listed {
        if let (Some(package), Some(t)) = (&item.package, &item.target) {
            item.location = found
                .remove(&(package.clone(), leaf(&t.test).into()))
                .flatten();
        }
    }
}

fn leaf(test: &str) -> &str {
    test.rsplit("::").next().unwrap_or(test)
}

/// Match rustfmt's ordinary test function shape. A macro-generated or
/// ambiguous body supplies no signature, so its original name still matters.
fn functions(text: &str, wanted: &HashSet<String>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let trimmed = line.trim_start();
        let Some(after) = trimmed.strip_prefix("fn ") else {
            continue;
        };
        let Some((name, args)) = after.split_once('(') else {
            continue;
        };
        if !wanted.contains(name) {
            continue;
        }
        let indent = &line[..line.len() - trimmed.len()];
        let Some((_, body)) = text[start..].split_once('{') else {
            continue;
        };
        if !args.contains(')') {
            continue;
        }
        let Some(end) = body
            .find(&format!("\n{indent}}}"))
            .or_else(|| body.find('}'))
        else {
            continue;
        };
        let signature = retired::hash(body[..end].trim());
        out.push((name.to_owned(), signature));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_rename_cannot_restore_a_deleted_test() {
        let wanted = HashSet::from(["old".into(), "new".into()]);
        let old = functions("fn old() {\n    assert!(a());\n}", &wanted);
        let new = functions("fn new() {\n    assert!(a());\n}", &wanted);
        assert_eq!(old[0].1, new[0].1);
        let mut listed = crate::checks::adapters::jsonl_list(r#"{"check":"unit:new"}"#, "unit");
        listed[0].location = Some(new[0].1.clone());
        let moved: Vec<_> = listed.iter().cloned().map(Arc::new).collect();
        let mut ledger = Page::default();
        ledger.signatures.insert(format!("source:{}", old[0].1));
        assert!(guard(&ledger, &moved).is_err());
        listed[0].location = None;
        let unlocated: Vec<_> = listed.into_iter().map(Arc::new).collect();
        assert!(guard(&ledger, &unlocated).is_ok());
    }
}
