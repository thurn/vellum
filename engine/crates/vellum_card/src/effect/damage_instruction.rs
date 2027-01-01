//! [`DamageInstruction`]: instructions that deal damage in other ways than [`crate::Effect::DealDamage`], or prevent it
//! (CR 120, CR 615), reached through [`crate::Effect::Damage`].

use crate::{
    AbilityIx, Amount, Filter, Objects, Players, PreventSide, Prevention, Recipients, SpecIx,
};

/// An instruction that deals or prevents damage.
#[derive(Clone, Copy, Debug)]
pub enum DamageInstruction {
    /// [`Effect::DealDamage`] to each object at one time, the amount read per recipient.
    DealDamageToEach { to: Objects, amount: Amount },
    /// Deal lethal damage to a permanent and the rest to its controller simultaneously (see CR 120.4a).
    DealDamageExcess { to: Recipients, amount: Amount },
    /// Only this damage can't be prevented (see CR 615.12).
    DealDamageUnpreventable { to: Recipients, amount: Amount },
    /// Damage to a creature can't be prevented or redirected (see CR 614.9, 615.12).
    DealDamageUnstoppable { to: Recipients, amount: Amount },
    /// Each source deals damage simultaneously, using its power for [`Amount::Power`] (see CR 120.2b).
    DealDamageFrom {
        from: Objects,
        to: &'static Recipients,
        amount: Amount,
    },
    /// "Each [permanent] deals damage to itself equal to its power" (`build::damage_to_themselves`).
    DealDamageToThemselves(Objects),
    /// Each source deals the same amount of damage to its own recipient simultaneously.
    DealDamageByEach(Objects, super::OwnRecipient, u8),
    /// [`DamageInstruction::DealDamageFrom`] with excess dealt to the recipient's controller (see CR 120.4a).
    DealDamageFromExcess {
        from: Objects,
        to: &'static Recipients,
        amount: Amount,
    },
    /// One source deals all parts at once, summing shared recipients (see CR 120.2b, CR 608.2h).
    DealDamageSplit {
        from: Objects,
        parts: &'static [(Recipients, Amount)],
    },
    /// To `player` or a planeswalker they control, chosen on resolution (see CR 120.3).
    DealDamageToPlayerOrPlaneswalker { player: Players, amount: Amount },
    /// Deal `primary` to target player or planeswalker and `others` to their creatures at once (`build::damage_target_and_creatures`; see CR 120.4, CR 608.2b).
    DamageTargetAndCreatures {
        index: SpecIx,
        primary: u8,
        others: u8,
    },
    /// Prevents matching damage this turn (CR 615.1a). With `from`, the controller chooses a source (CR 609.7a) unless [`Prevention::covers_each_source`].
    PreventDamage {
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
        then: Option<AbilityIx>,
    },
}
