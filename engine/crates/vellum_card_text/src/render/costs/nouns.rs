//! The objects a cost chooses, named as its words name them.

use super::super::Ctx;
use super::super::filters::{Kind, Noun};
use super::super::words::{counted, number};
use crate::cost::{Chosen, Measure};

impl Ctx {
    /// As many of `noun` as `chosen` measures: "a creature", "another creature", "two other
    /// creatures".
    pub(super) fn chosen_nouns(chosen: Chosen, noun: &Noun, kind: Kind) -> Option<String> {
        Some(match chosen.measure {
            Measure::Count(1) if chosen.other => format!("another {}", noun.singular(kind)),
            // The last left to choose of several with different names is one like any other.
            Measure::Count(1) | Measure::DifferentNames(1) | Measure::SameName(1) => {
                noun.indefinite(kind)
            }
            Measure::Count(n) if chosen.other => {
                format!("{} other {}", number(n), noun.plural(kind))
            }
            // That they share a color is said after the hand they come from.
            Measure::Count(n) | Measure::SharedColor(n) => {
                counted(n, &noun.singular(kind), &noun.plural(kind))
            }
            Measure::TotalPower(n) => format!(
                "any number of {}untapped {} with total power {n} or more",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::CardTypes(_)
            | Measure::TotalManaValue(_)
            | Measure::ManaSymbols(..)
            | Measure::TargetsManaValue => {
                format!(
                    "any number of {}{}",
                    if chosen.other { "other " } else { "" },
                    noun.plural(kind)
                )
            }
            Measure::All => format!(
                "all {}{} you control",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::CountOf(_) => noun.plural(kind),
            Measure::HalfUp => format!("half the {} you control, rounded up", noun.plural(kind)),
            Measure::AtLeast(0) => format!(
                "any number of {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::AtLeast(n) => format!("{} or more {}", number(n), noun.plural(kind)),
            Measure::DifferentNames(n) => {
                format!("{} {} with different names", number(n), noun.plural(kind))
            }
            Measure::SameName(n) => {
                format!("{} {} with the same name", number(n), noun.plural(kind))
            }
            // "Two that share a card type" names no kind of object, so a prompt says what they are.
            Measure::SharedCardType(1) => noun.indefinite(kind),
            Measure::SharedCardType(n) => {
                format!("{} {} that share a card type", number(n), noun.plural(kind))
            }
            Measure::TotalManaValueX => format!(
                "one or more {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            // Harmonize's "up to one untapped creature".
            Measure::UpTo(1) => format!("up to one untapped {}", noun.singular(kind)),
            Measure::UpTo(n) => format!("up to {} untapped {}", number(n), noun.plural(kind)),
            Measure::ExactlyX => format!(
                "X {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            // Each kind has a noun of its own ([`Ctx::one_for_each_kind`]).
            Measure::EachOf(_)
            | Measure::SharedCreatureType(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana => return None,
        })
    }
}
