//! The instructions that give permanents a designation or end one ([`DesignationEffect`]).
//!
//! Implements: none. The module of each designation implements its rules.

use vellum_card::DesignationEffect;

use super::{detain, renown, saddle, suspect};
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// Carries out one [`DesignationEffect`].
pub(super) fn designation<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: DesignationEffect,
) -> Result<Outcome<L>, Stop> {
    match effect {
        DesignationEffect::Detain(objects) => Ok(detain::instruction(run, objects)?),
        DesignationEffect::BecomeRenowned(objects) => Ok(renown::instruction(run, objects)?),
        DesignationEffect::BecomeSaddled(objects) => Ok(saddle::instruction(run, objects)?),
        DesignationEffect::Suspect(objects) => suspect::instruction(run, objects),
        DesignationEffect::Unsuspect(objects) => Ok(suspect::end(run, objects)?),
        DesignationEffect::Ungoad(objects) => Ok(crate::actions::goad::end(run, objects)),
        DesignationEffect::GoadNamedHere => Ok(crate::actions::goad::named_here(run)?),
    }
}
