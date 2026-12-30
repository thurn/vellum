//! Amounts: how many, or how much.

use crate::Types;
use crate::effect::{Objects, Players};

mod aggregate;
mod divided;
mod number;
mod paid;
mod payment;
mod resolution;
mod tallied;

pub use aggregate::Quality;
pub use divided::DividedTotal;
pub use number::Amount;
pub use payment::PaidAmount;

impl Amount {
    /// "The number of card types among [objects]" ([CR 300.1]): each card type counted once,
    /// however many of the cards have it. Tokens are not cards and count for nothing.
    ///
    /// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
    #[allow(non_snake_case, reason = "it keeps the name of the amount it became")]
    pub const fn CardTypesAmong(objects: &'static Objects) -> Amount {
        Amount::Distinct(Quality::CardType, objects)
    }

    /// "The number of other spells you've cast this turn", as a resolving spell counts them.
    /// A spell that was cast is one of the spells counted and is left out, and a copy that was
    /// not cast is not counted to begin with.
    pub const OTHER_SPELLS_CAST: Amount = Amount::If {
        condition: &crate::Condition::Cast(Objects::This),
        then: &Amount::Difference(&Amount::SpellsCast(Players::You), &Amount::Fixed(1)),
        otherwise: &Amount::SpellsCast(Players::You),
    };

    /// "The total mana value of other spells you've cast this turn", as a resolving spell counts
    /// it. A spell that was cast is one of those counted, so its own mana value is taken off. A
    /// copy that was not cast is not counted to begin with, and neither is a spell that another
    /// player cast and you now control.
    pub const OTHER_SPELLS_CAST_MANA_VALUE: Amount = Amount::If {
        condition: &crate::Condition::Cast(Objects::This),
        then: &Amount::Difference(
            &Amount::Tally(
                Players::You,
                crate::Tally::SpellsCastManaValue,
                crate::Span::ThisTurn,
            ),
            &Amount::ManaValue(Objects::This),
        ),
        otherwise: &Amount::Tally(
            Players::You,
            crate::Tally::SpellsCastManaValue,
            crate::Span::ThisTurn,
        ),
    };

    /// "Each other spell cast this turn", by any player, counted as a permanent enters. The
    /// permanent's own spell is left out if anyone cast it, even a player who has since lost
    /// control of it, which [`crate::Condition::Cast`] would not say. Spells cast while it was
    /// on the stack count, and a copy that was not cast does not.
    pub const OTHER_SPELLS_CAST_BY_ANYONE: Amount = Amount::If {
        condition: &crate::Condition::Is(Objects::This, crate::Filter::WasCast),
        then: &Amount::Difference(&Amount::SpellsCast(Players::EachPlayer), &Amount::Fixed(1)),
        otherwise: &Amount::SpellsCast(Players::EachPlayer),
    };

    /// "The number of different powers among [objects]", what coven compares.
    #[allow(non_snake_case, reason = "it keeps the name of the amount it became")]
    pub const fn DifferentPowers(objects: &'static Objects) -> Amount {
        Amount::Distinct(Quality::Power, objects)
    }

    /// The card types this counts the permanents of, if it is "the number of [permanents of these
    /// types] you control" where "you" is the player who would cast a spell. The filter of a rule
    /// about casting binds `ThatPlayer` to that player.
    pub const fn casters_permanents(&self) -> Option<Types> {
        if let Amount::Count(Objects::All {
            zone: crate::Zone::Battlefield,
            filter:
                crate::Filter::All(
                    [
                        crate::Filter::Types(types),
                        crate::Filter::Whose(Players::ThatPlayer),
                    ]
                    | [
                        crate::Filter::Whose(Players::ThatPlayer),
                        crate::Filter::Types(types),
                    ],
                ),
        }) = self
        {
            Some(*types)
        } else {
            None
        }
    }

    /// Whether a cast restriction compares mana value with the lands its prospective caster
    /// controls ([`Amount::casters_permanents`]).
    pub const fn counts_casters_lands(&self) -> bool {
        matches!(self.casters_permanents(), Some(Types::LAND))
    }
}
