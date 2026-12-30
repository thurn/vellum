//! A number of targets that is a multiple of X, or an amount the game counts.

use super::{TargetKind, TargetSpec};
use crate::effect::{Amount, PaidAmount};
use crate::filter::Filter;

impl TargetSpec {
    /// "Up to twice X target": at most `times` targets for each point of the announced X
    /// ([CR 601.2c]), as Erebos's Intervention's "Exile up to twice X target cards from
    /// graveyards" says.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_scaled_x(times: u8, kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            x_times: times,
            ..TargetSpec::up_to_x(kind, filter)
        }
    }

    /// "Up to X target ..., where X is [amount]": at most the amount, counted as the targets are
    /// chosen ([CR 601.2c]): "Once the number of targets the spell has is determined, that number
    /// doesn't change, even if the information used to determine the number of targets does."
    /// Mogis's Marauder counts its controller's devotion to black.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_amount(
        amount: &'static Amount,
        kind: TargetKind,
        filter: Filter,
    ) -> TargetSpec {
        TargetSpec {
            up_to_amount: Some(amount),
            ..TargetSpec::up_to_one(kind, filter)
        }
    }

    /// "Choose [a target], then choose another [target] for each time this spell was kicked":
    /// one target and one more for each payment of its multikicker cost, all of them different.
    /// The number of kicks is announced before the targets ([CR 601.2b]): "If the spell has
    /// alternative or additional costs that will be paid as it's being cast such as buyback or
    /// kicker costs (see rules 118.8 and 118.9), the player announces their intentions to pay any
    /// or all of those costs". It is only the one target of a spell with multikicker
    /// ([`crate::CastingOption::Multikicker`]). It may be cast with a single legal target, and
    /// then it can't be kicked. Comet Storm and Strength of the Tajuru.
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    pub const fn one_and_one_for_each_kick(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            minimum: 1,
            ..TargetSpec::up_to_amount(
                &Amount::Plus(1, &Amount::Paid(PaidAmount::TimesKicked)),
                kind,
                filter,
            )
        }
    }

    /// "Destroy target artifact. For each additional [cost] you paid, destroy another target
    /// artifact.": one target and one more for each payment of the spell's costs that may be paid any
    /// number of times ([`crate::CastingOption::Repeated`]), all of them different. Like
    /// [`TargetSpec::one_and_one_for_each_kick`]'s, the number is settled before the targets are
    /// chosen, and there are no more payments than there are targets for them. It is only the one
    /// target of a spell that lists two such costs. Primitive Justice.
    pub const fn one_and_one_for_each_payment(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            minimum: 1,
            ..TargetSpec::up_to_amount(
                &Amount::Plus(
                    1,
                    &Amount::Sum(
                        &Amount::Paid(PaidAmount::TimesPaid(0)),
                        &Amount::Paid(PaidAmount::TimesPaid(1)),
                    ),
                ),
                kind,
                filter,
            )
        }
    }

    /// Whether it is [`TargetSpec::one_and_one_for_each_payment`]'s, whose number is one more than
    /// the payments and is not asked.
    pub const fn counts_payments(&self) -> bool {
        self.minimum == 1
            && matches!(
                self.up_to_amount,
                Some(Amount::Plus(
                    1,
                    Amount::Sum(
                        Amount::Paid(PaidAmount::TimesPaid(0)),
                        Amount::Paid(PaidAmount::TimesPaid(1))
                    )
                ))
            )
    }

    /// Whether it is [`TargetSpec::one_and_one_for_each_kick`]'s, whose number is one more than
    /// the times its spell was kicked and is not asked.
    pub const fn counts_kicks(&self) -> bool {
        self.minimum == 1
            && matches!(
                self.up_to_amount,
                Some(Amount::Plus(1, Amount::Paid(PaidAmount::TimesKicked)))
            )
    }
}
