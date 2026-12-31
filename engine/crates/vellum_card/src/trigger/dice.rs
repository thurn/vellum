//! Constructors of the triggers on rolling dice and flipping coins.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever [whose] roll one or more dice."
    pub const fn rolled_dice(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::RolledDice, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll one or more dice, ... equal to the result": [`Trigger::rolled_dice`],
    /// with the total of the dice kept as [`crate::Amount::Carried`] ([`TriggerEvent::DiceKept`]).
    /// Vexing Puzzlebox.
    pub const fn dice_kept(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::DiceKept, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] win a coin flip", once for each flip won
    /// ([`TriggerEvent::WinsCoinFlip`]): Chance Encounter and Tavern Scoundrel.
    pub const fn wins_coin_flip(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::WinsCoinFlip, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] lose a coin flip", once for each flip lost
    /// ([`TriggerEvent::LosesCoinFlip`]): Karplusan Minotaur.
    pub const fn loses_coin_flip(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::LosesCoinFlip, Subject::A(Filter::Any)).whose(whose)
    }

    /// "When [whose] roll a natural [n]."
    pub const fn rolled_natural(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledNatural(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a die's highest natural result", once for each die kept that shows its
    /// highest face ([`TriggerEvent::NaturalMaximum`]): Netherese Puzzle-Ward.
    pub const fn natural_maximum(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::NaturalMaximum, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a [n] or higher", once for each die whose result is
    /// ([`TriggerEvent::RolledAtLeast`]): Mr. House, President and CEO.
    pub const fn rolled_at_least(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledAtLeast(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a [n]", once for each die whose result is
    /// ([`TriggerEvent::RolledValue`]).
    pub const fn rolled_value(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledValue(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a 1 or 2", once for each die whose result is from `min` to `max`
    /// ([`TriggerEvent::RolledDieInRange`]): Atomwheel Acrobats.
    pub const fn rolled_in_range(whose: Players, min: i64, max: i64) -> Trigger {
        Trigger::of(
            TriggerEvent::RolledDieInRange { min, max },
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] roll your third die each turn" ([`TriggerEvent::RolledNthDie`]): Resolute
    /// Veggiesaur.
    pub const fn rolled_nth_die(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledNthDie(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a die", once for each die ([`TriggerEvent::RollsDie`]): The Space
    /// Family Goblinson.
    pub const fn rolls_die(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::RollsDie, Subject::A(Filter::Any)).whose(whose)
    }
}
