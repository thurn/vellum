//! The total an amount divides among targets.

use super::Amount;

/// The total divided among a spell's or ability's targets ([`Amount::Divided`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DividedTotal {
    /// Fury divides a fixed 4 damage. Elven Rite distributes two +1/+1 counters.
    Fixed(u8),
    /// Rolling Thunder and Aurelia's Fury divide the X announced for the spell.
    X,
    /// "X damage divided as you choose among any number of targets, where X is the number of
    /// lands you control" (Ureni, the Song Unending): the amount is read as the targets are
    /// chosen and the division is announced ([CR 601.2d]): "If the spell requires the player
    /// to divide or distribute an effect (such as damage or counters) among one or more
    /// targets, the player announces the division." It stays as announced, whatever the
    /// amount has become as the ability resolves.
    ///
    /// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
    Of(&'static Amount),
    /// "Choose a total from zero to this amount before assigning shares": "distribute up to
    /// that many +1/+1 counters among any number of other target creatures" (Lathiel). The
    /// amount is read as the targets are chosen, and the player chooses a total no greater
    /// than it, which gives each target at least one (see CR 601.2d). With no target there
    /// is nothing to choose.
    UpTo(&'static Amount),
    /// "Divide the amount carried by this reflexive trigger" ([`Amount::Carried`]): "When you
    /// do, distribute X +1/+1 counters among any number of target Elves" (Numa, Joraga
    /// Chieftain). Its targets are [`crate::TargetSpec::up_to_carried`].
    ///
    /// [`Amount::Carried`]: crate::Amount::Carried
    Carried,
}
