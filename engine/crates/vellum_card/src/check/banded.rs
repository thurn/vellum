//! Where a definition may ask what is banded with the permanent with the ability
//! ([`Filter::BandedWithThis`]): only as the recipients of a prevention of all damage.

use super::scope::BANDED_ELSEWHERE;
use super::{Checked, Objects, Rewrite, Zone};
use crate::continuous::{DamageMatch, Replaced, Replacement};
use crate::effect::Recipients;
use crate::filter::Filter;

/// Whether the source or the recipients of `matching` ask it.
pub(super) const fn matching(matching: &DamageMatch) -> bool {
    if matching.source.reads_banded_with() {
        return true;
    }
    if let Some(Recipients::Permanents(objects) | Recipients::Both(_, objects)) = matching.to
        && let Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. }) = objects
    {
        return filter.reads_banded_with();
    }
    false
}

/// Refuses it in `replacement` but as every recipient of a prevention of all damage, whose reader
/// compares the whole filter.
pub(super) const fn replacement(replacement: &Replacement) -> Checked {
    let elsewhere = if let Replaced::Damage(damage) = replacement.replaces {
        matching(damage)
            && (damage.source.reads_banded_with()
                || !matches!(replacement.rewrite, Rewrite::PreventAll)
                || !matches!(
                    damage.to,
                    Some(Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::BandedWithThis,
                    }))
                ))
    } else if let Replaced::OtherDies(filter) | Replaced::ThisAttaches(filter) =
        replacement.replaces
    {
        filter.reads_banded_with()
    } else {
        false
    };
    if elsewhere {
        Err(BANDED_ELSEWHERE)
    } else {
        Ok(())
    }
}
