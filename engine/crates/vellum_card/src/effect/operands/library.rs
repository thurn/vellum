//! The operands of an instruction that looks through cards, most often a library's.

use super::super::taken_filters::{first_taken_of, taken_of};
use super::{Operands, search};
use crate::effect::{Effect, Taken};

/// The expressions `effect` holds.
#[allow(clippy::too_many_lines)] // A line or five per entry.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "`Effect::operands` sends only these here"
)]
pub(super) const fn held(effect: &Effect) -> Operands<'_> {
    match effect {
        Effect::ExileUntil {
            player, matching, ..
        } => match matching {
            super::super::ExileMatch::Card { filter, below } => Operands {
                amount: below.as_ref(),
                ..Operands::of_players(player).filter(Some(filter))
            },
            super::super::ExileMatch::Cards { filter, count } => {
                (Operands::of_players(player).amount(count)).filter(Some(filter))
            }
            super::super::ExileMatch::SharesTypeWithTriggeringSpell
            | super::super::ExileMatch::TotalManaValue(_) => Operands::of_players(player),
        },
        Effect::Dig {
            player,
            library,
            look,
            take,
            ..
        } => Operands {
            // The player who may take one of the exiled cards acts too.
            others: if let Taken::ExileThenShare { chooser, .. } = take {
                Some(chooser)
            } else {
                *library
            },
            condition: match take {
                Taken::PutIf { condition, .. } => Some(condition),
                Taken::None
                | Taken::Choose(_)
                | Taken::ChooseLooked(_)
                | Taken::ChooseRevealed(_)
                | Taken::ChooseThen(..)
                | Taken::ChooseThenRevealed(..)
                | Taken::ChooseElse(..)
                | Taken::ChooseTotal(_)
                | Taken::ChooseRevealedTotal { .. }
                | Taken::MayTakeRevealed(_)
                | Taken::RevealAllMatching { .. }
                | Taken::RandomRevealed { .. }
                | Taken::MayCastFreeBelow(_)
                | Taken::MayCastFree
                | Taken::RevealMayCastBelowOrHand(_)
                | Taken::ExileThenShare { .. }
                | Taken::RevealMayCastFreeAtMost(_)
                | Taken::OneOfEach(..)
                | Taken::OneOfEachLooked(_)
                | Taken::OneOfEachThenOne { .. }
                | Taken::OneOfEachType
                | Taken::OneOfEachColorPair
                | Taken::OneOfEachCastNoncreatureType
                | Taken::ExiledOneOfEachType
                | Taken::IntoHand(_)
                | Taken::Alternate { .. }
                | Taken::FaceDownPile { .. }
                | Taken::RevealedPiles { .. }
                | Taken::OneFromRevealedPileRestBottom { .. }
                | Taken::SeparatedBy { .. }
                | Taken::OpponentSeparatesPiles
                | Taken::ExiledPiles { .. }
                | Taken::SearchOneOfTwoPiles { .. }
                | Taken::ExiledFaceDownPile { .. }
                | Taken::ChooseAmount(..)
                | Taken::FaceDown(_) => None,
            },
            size: if let Taken::IntoHand(amount)
            | Taken::MayCastFreeBelow(amount)
            | Taken::RevealMayCastBelowOrHand(amount)
            | Taken::RevealMayCastFreeAtMost(amount)
            | Taken::ChooseAmount(_, amount) = take
            {
                Some(*amount)
            } else if let Taken::ChooseRevealedTotal { budget, .. } = take {
                Some(*budget)
            } else {
                None
            },
            also: first_taken_of(take),
            ..Operands::of_players(player)
                .amount(look)
                .filter(taken_of(take))
        },
        Effect::Fateseal {
            player,
            library,
            count,
        } => Operands {
            others: Some(library),
            ..Operands::of_players(player).amount(count)
        },
        Effect::Search {
            player,
            filter,
            count,
            found,
        } => search::search(player, filter, count, found),
        Effect::SearchZones {
            searcher,
            owner,
            filter,
            count,
            found,
            ..
        } => Operands {
            others: Some(owner),
            size: found.counters(),
            ..Operands::of_players(searcher)
                .amount(count)
                .filter(Some(filter))
        },
        _ => panic!("asked only of its own instructions"),
    }
}
