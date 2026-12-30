//! Checks of an instruction that divides a total among its targets.

use crate::check::{Checked, Malformed, Scope};
use crate::effect::{DividedTotal, Objects, Players, Recipients};

impl Scope<'_> {
    pub(super) const fn divided_target(
        self,
        spec: crate::SpecIx,
        total: DividedTotal,
        allow_players: bool,
    ) -> Checked {
        let targets = self.ability.targets();
        if spec.index() >= targets.len() {
            return Err(Malformed::Target);
        }
        if let DividedTotal::Of(amount) | DividedTotal::UpTo(amount) = total
            && let Err(malformed) = self.amount(amount)
        {
            return Err(malformed);
        }
        if matches!(total, DividedTotal::Carried)
            && let Err(malformed) = self.amount(&crate::Amount::Carried)
        {
            return Err(malformed);
        }
        let target = targets[spec.index()];
        let total_ok = match total {
            DividedTotal::Fixed(n) => n > 0 && target.shares_fixed(n),
            DividedTotal::X => target.up_to_x,
            DividedTotal::Of(_) | DividedTotal::UpTo(_) => {
                // "Up to X targets, where X is [amount]" counts them as they are chosen.
                target.optional
                    && !target.up_to_x
                    && (target.count > 1 || target.up_to_amount.is_some())
            }
            DividedTotal::Carried => target.up_to_carried,
        };
        let kind_ok = if allow_players {
            matches!(
                target.kind,
                crate::TargetKind::Permanent
                    | crate::TargetKind::Player
                    | crate::TargetKind::PermanentOrPlayer
            )
        } else {
            matches!(target.kind, crate::TargetKind::Permanent)
        };
        if target.required() <= 1 && total_ok && kind_ok {
            Ok(())
        } else {
            Err(Malformed::Target)
        }
    }

    /// An even division names only its own target, as recipients.
    pub(super) const fn divided_evenly(
        self,
        to: &Recipients,
        spec: crate::SpecIx,
        total: DividedTotal,
    ) -> Checked {
        let own = match to {
            Recipients::Both(Players::Target(a), Objects::Target(b)) => {
                a.index() == spec.index() && b.index() == spec.index()
            }
            Recipients::Permanents(Objects::Target(a)) => a.index() == spec.index(),
            Recipients::Players(_)
            | Recipients::Permanents(_)
            | Recipients::Both(..)
            | Recipients::AttackedBy(_)
            | Recipients::PlayersWho(..)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_) => false,
        };
        match total {
            _ if !own => Err(Malformed::Target),
            DividedTotal::Fixed(_) | DividedTotal::X => Ok(()),
            DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => self.amount(amount),
            DividedTotal::Carried => self.amount(&crate::Amount::Carried),
        }
    }
}
