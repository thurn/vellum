//! The second pass over `covered_by` and `repeats`, once every family is declared.

use super::Manifest;

/// Every `covered_by` names a declared family, and no family covers itself, directly or
/// through a chain. Returns the family at fault and what is wrong.
pub(super) fn check(manifest: &Manifest) -> Result<(), (String, String)> {
    for (name, declared) in &manifest.families {
        if let Some(other) = &declared.family.repeats
            && (other == name || !manifest.families.contains_key(other))
        {
            return Err((
                name.clone(),
                format!("`repeats` must name another declared family, not {other:?}"),
            ));
        }
    }
    for (name, covering) in &manifest.covered_by {
        if !manifest.families.contains_key(covering) {
            return Err((
                name.clone(),
                format!("no family named {covering:?} is declared"),
            ));
        }
        let mut at = covering;
        for _ in 0..=manifest.covered_by.len() {
            if at == name {
                return Err((name.clone(), "the family covers itself".to_owned()));
            }
            match manifest.covered_by.get(at) {
                Some(next) => at = next,
                None => break,
            }
        }
    }
    Ok(())
}
