//! Which static abilities can go on without their permanent ([`vellum_card::Ability::lingering`]).
//!
//! Implements: none. Checks static ability definitions for the parent module.

use vellum_card::{Ability, Modification, Objects, Zone};

use super::{Inputs, Unapplied};

/// Refuses one whose effect the layers could not apply once its permanent is gone. It affects the
/// permanents that a filter accepts, with no "as long as", and reads nothing that a mutator marks
/// the results stale for, because the layers gather those inputs from permanents. It gives no
/// ability, whose source would be the permanent that left. It begins in layer 4, before an effect
/// could take the ability away, so that it always goes on (`crate::State::start_lingering`).
pub(super) fn check(ability: &Ability) -> Result<(), Unapplied> {
    let Some(spec) = ability.layer().filter(|_| ability.lingers()) else {
        return Ok(());
    };
    let of_a_group = matches!(
        spec.affected,
        Objects::All {
            zone: Zone::Battlefield,
            ..
        }
    );
    let plain = spec.modifications.iter().all(|part| {
        matches!(
            part,
            Modification::AddTypes(_)
                | Modification::RemoveTypes(_)
                | Modification::SetTypes(_)
                | Modification::AddKeywords(_)
                | Modification::LoseKeywords(_)
                | Modification::LoseAllAbilities
                | Modification::SetBasePt(..)
                | Modification::ModifyPt(..)
                | Modification::ModifyPtBy { .. }
        )
    });
    let begins_early = spec.modifications.iter().any(|part| {
        matches!(
            part,
            Modification::AddTypes(_) | Modification::RemoveTypes(_) | Modification::SetTypes(_)
        )
    });
    if of_a_group
        && plain
        && begins_early
        && spec.condition.is_none()
        && Inputs::of_effect(spec) == Inputs::NONE
    {
        Ok(())
    } else {
        Err(Unapplied::Lingering)
    }
}
