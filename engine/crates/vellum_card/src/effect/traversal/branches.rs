//! How an instruction reaches the instructions inside it.

use crate::cost::Cost;
use crate::effect::{Condition, Effect};

/// The instructions an effect can run, with the condition or cost that controls them.
pub(crate) enum Branches<'a> {
    Sequence(&'static [Effect]),
    /// The branches of an [`Effect::OneOf`], of which it runs the one its player chooses.
    OneOf(&'static [Effect]),
    If {
        condition: &'a Condition,
        then: &'static Effect,
        otherwise: Option<&'static Effect>,
    },
    May(&'static Effect),
    Unless(&'static Effect, &'a Cost),
    /// An effect in which [`crate::effect::Players::ThatPlayer`] is a player the instruction names.
    ForEachPlayer(&'static Effect),
    /// An [`Effect::FirstWilling`]'s accept (binds [`crate::effect::Players::ThatPlayer`]) and decline branches.
    FirstWilling(&'static Effect, &'static Effect),
    ForEachObject(&'static Effect),
    /// An [`Effect::Repeat`]'s body, with what keeps it going or counts its passes, if any.
    Repeat {
        body: &'static Effect,
        condition: Option<&'static Condition>,
        action: Option<&'static Effect>,
        times: Option<&'static crate::effect::Amount>,
    },
    /// The body of [`Effect::ExileUntil`] or [`Effect::ForEachColor`], after a discover, or
    /// the actions of a prize ([`crate::effect::ChoiceEffect::ClaimPrize`]).
    Within(&'static Effect),
    /// The `zero_or_less` branch and rows of an [`Effect::RollDie`], or the rows of a
    /// [`crate::effect::ChoiceEffect::ResultTable`].
    Table(&'static [Effect], &'static [crate::effect::DieResult]),
    /// What a [`crate::effect::CoinFlips`] does for the flips won, for those lost, and if all were won,
    /// or what [`crate::effect::ChoiceEffect::FlipPair`] does for two heads and two tails, then nothing.
    Flips([&'static Effect; 3]),
    Single,
}
