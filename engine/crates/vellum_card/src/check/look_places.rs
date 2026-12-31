//! Which of a look's ways of choosing may send cards where, and what [`Effect::Dig`] allows.

use super::{Checked, Malformed};
use crate::effect::{Amount, Choose, Effect, LibraryOrder, LibraryRest, PutTo, Quality, Taken};
use crate::filter::Filter;

/// Whether a look's choice names a destination that its way of choosing doesn't have. Only a
/// choice from cards revealed puts the lands among its cards after the rest, and a look's cards
/// are its looker's own, so none enters under another's control. None enters attacking.
/// One card alone goes to the bottom of the library ([`PutTo::LibraryBottom`]), as the second of two
/// picks: every other card there is among "the rest".
pub(super) const fn misplaced_take(take: &Taken) -> bool {
    puts_on_bottom(take)
        || reveals_on_top_or_attacks_outside_choose(take)
        || matches!(
            take,
            Taken::Choose(Choose {
                to: PutTo::BattlefieldLandsTapped
                    | PutTo::BattlefieldUnderYours { .. }
                    | PutTo::BattlefieldAttachedTo(_)
                    | PutTo::BattlefieldIfElseHand(_)
                    | PutTo::CastFreeOrBottom,
                ..
            }) | Taken::ChooseLooked(Choose {
                to: PutTo::BattlefieldLandsTapped | PutTo::CastFreeOrBottom,
                ..
            }) | Taken::ChooseRevealed(Choose {
                to: PutTo::CastFreeOrBottom,
                ..
            })
        )
}

/// Whether `to` is a place that only a [`Taken::Choose`] has ([`PutTo::RevealOnTop`],
/// [`PutTo::LandsTappedElseHand`]) or that no
/// look has ([`PutTo::BattlefieldAttacking`], [`PutTo::BattlefieldIfElseHand`]).
const fn on_top_or_attacking(to: PutTo) -> bool {
    matches!(
        to,
        PutTo::RevealOnTop
            | PutTo::LandsTappedElseHand
            | PutTo::BattlefieldAttacking
            | PutTo::BattlefieldIfElseHand(_)
    )
}

const fn reveals_on_top_or_attacks_outside_choose(take: &Taken) -> bool {
    match take {
        Taken::ChooseAmount(choose, _)
        | Taken::ChooseLooked(choose)
        | Taken::ChooseRevealed(choose) => on_top_or_attacking(choose.to),
        Taken::ChooseTotal(choose) => on_top_or_attacking(choose.to),
        Taken::ChooseRevealedTotal { choice, .. } => on_top_or_attacking(choice.to),
        Taken::ChooseElse(first, then)
        | Taken::ChooseThen(first, then)
        | Taken::ChooseThenRevealed(first, then) => {
            on_top_or_attacking(first.to) || on_top_or_attacking(then.to)
        }
        Taken::OneOfEach(_, to)
        | Taken::RevealAllMatching { to, .. }
        | Taken::RandomRevealed { to, .. } => on_top_or_attacking(*to),
        Taken::Choose(_)
        | Taken::OneOfEachLooked(_)
        | Taken::OneOfEachThenOne { .. }
        | Taken::None
        | Taken::PutIf { .. }
        | Taken::IntoHand(_)
        | Taken::MayTakeRevealed(_)
        | Taken::MayCastFreeBelow(_)
        | Taken::MayCastFree
        | Taken::RevealMayCastBelowOrHand(_)
        | Taken::ExileThenShare { .. }
        | Taken::RevealMayCastFreeAtMost(_)
        | Taken::OneOfEachType
        | Taken::OneOfEachColorPair
        | Taken::OneOfEachCastNoncreatureType
        | Taken::ExiledOneOfEachType
        | Taken::Alternate { .. }
        | Taken::FaceDownPile { .. }
        | Taken::RevealedPiles { .. }
        | Taken::OneFromRevealedPileRestBottom { .. }
        | Taken::SeparatedBy { .. }
        | Taken::OpponentSeparatesPiles
        | Taken::ExiledPiles { .. }
        | Taken::SearchOneOfTwoPiles { .. }
        | Taken::ExiledFaceDownPile { .. }
        | Taken::FaceDown(_) => false,
    }
}

const fn puts_on_bottom(take: &Taken) -> bool {
    match take {
        Taken::Choose(choose)
        | Taken::ChooseAmount(choose, _)
        | Taken::ChooseLooked(choose)
        | Taken::ChooseRevealed(choose) => matches!(choose.to, PutTo::LibraryBottom),
        Taken::ChooseElse(first, then) => {
            matches!(first.to, PutTo::LibraryBottom) || matches!(then.to, PutTo::LibraryBottom)
        }
        Taken::ChooseThen(first, then) | Taken::ChooseThenRevealed(first, then) => {
            matches!(first.to, PutTo::LibraryBottom)
                || matches!(then.to, PutTo::LibraryBottom) && (then.count != 1 || then.up_to)
        }
        // Every match moves at once with nothing asked, so no place that offers or asks.
        Taken::RevealAllMatching { to, .. } | Taken::RandomRevealed { to, .. } => matches!(
            to,
            PutTo::LibraryBottom
                | PutTo::CastFreeOrBottom
                | PutTo::BattlefieldOrHand { .. }
                | PutTo::BattlefieldOrHandIf { .. }
                | PutTo::MayEnterMatchingElseHand(_)
        ),
        // [`misplaced_total`] and the check of one card of each kind name the places they allow.
        Taken::ChooseTotal(_)
        | Taken::ChooseRevealedTotal { .. }
        | Taken::OneOfEach(..)
        | Taken::OneOfEachLooked(_)
        | Taken::OneOfEachThenOne { .. }
        | Taken::None
        | Taken::PutIf { .. }
        | Taken::IntoHand(_)
        | Taken::MayTakeRevealed(_)
        | Taken::MayCastFreeBelow(_)
        | Taken::MayCastFree
        | Taken::RevealMayCastBelowOrHand(_)
        | Taken::ExileThenShare { .. }
        | Taken::RevealMayCastFreeAtMost(_)
        | Taken::OneOfEachType
        | Taken::OneOfEachColorPair
        | Taken::OneOfEachCastNoncreatureType
        | Taken::ExiledOneOfEachType
        | Taken::Alternate { .. }
        | Taken::FaceDownPile { .. }
        | Taken::RevealedPiles { .. }
        | Taken::OneFromRevealedPileRestBottom { .. }
        | Taken::SeparatedBy { .. }
        | Taken::OpponentSeparatesPiles
        | Taken::ExiledPiles { .. }
        | Taken::SearchOneOfTwoPiles { .. }
        | Taken::ExiledFaceDownPile { .. }
        | Taken::FaceDown(_) => false,
    }
}

/// Whether cards taken up to a total would go somewhere that asks more of them, or some would
/// be kept on top: they go together, onto the battlefield or into the hand unrevealed.
pub(super) const fn misplaced_total(take: &Taken, top: u8) -> bool {
    if let Taken::ChooseTotal(&crate::effect::ChooseTotal { to, .. })
    | Taken::ChooseRevealedTotal {
        choice: &Choose { to, .. },
        ..
    } = *take
    {
        top > 0
            || !matches!(
                to,
                PutTo::Battlefield { .. } | PutTo::Hand { reveal: false }
            )
    } else {
        false
    }
}

/// A look at the top of a library ([`Effect::Dig`]). Another player's library allows exiling
/// cards face down or revealing and choosing among them, with the rest going to the bottom in a
/// random order and nothing kept on top; putting one card back and the rest into its owner's
/// graveyard; or putting all of them back in any order.
#[allow(clippy::too_many_lines)] // One exhaustive match of what each way of taking cards allows.
pub(super) const fn dig(effect: &Effect) -> Checked {
    let Effect::Dig {
        library,
        take,
        top,
        rest,
        top_optional,
        ..
    } = effect
    else {
        return Ok(());
    };
    if misplaced_take(take) || misplaced_total(take, *top) {
        return Err(Malformed::Dig);
    }
    match (take, rest) {
        (Taken::FaceDown(1..), LibraryRest::Bottom(LibraryOrder::Random)) if *top == 0 => Ok(()),
        // Another player may know the order of their own library, which the looker would change.
        (Taken::FaceDown(1..), LibraryRest::Bottom(LibraryOrder::Any))
            if *top == 0 && matches!(library, None | Some(crate::Players::You)) =>
        {
            Ok(())
        }
        // The exile is followed by a shuffle, and the exiled cards are all shared out.
        (Taken::ExileThenShare { max: 1.., .. }, LibraryRest::Shuffled)
            if *top == 0 && library.is_none() =>
        {
            Ok(())
        }
        (Taken::FaceDown(_) | Taken::ExileThenShare { .. }, _) => Err(Malformed::Dig),
        // "If you don't cast it, put it into your hand."
        (Taken::RevealMayCastBelowOrHand(_), rest)
            if *top > 0 || !matches!(rest, LibraryRest::Hand) =>
        {
            Err(Malformed::Dig)
        }
        // "Then put the other on the top or bottom of your library" follows a choice.
        (take, LibraryRest::TopOrBottom) if !matches!(take, Taken::Choose(_)) || *top > 0 => {
            Err(Malformed::Dig)
        }
        // "Then shuffle" is worded only after a choice of cards to put somewhere, looked at or
        // revealed.
        (take, LibraryRest::Shuffled)
            if !matches!(take, Taken::Choose(_) | Taken::ChooseRevealed(_)) || *top > 0 =>
        {
            Err(Malformed::Dig)
        }
        // "Put one back and the rest into that player's graveyard" (Dimir Charm).
        (Taken::None, LibraryRest::Graveyard)
            if *top == 1
                && !*top_optional
                && matches!(library, Some(crate::Players::Target(_))) =>
        {
            Ok(())
        }
        // "Look at the top three cards of target player's library, then put them back in any
        // order" (Architects of Will).
        (Taken::None, LibraryRest::Top) if *top == 0 && !*top_optional => Ok(()),
        // "Look at the top two cards of that library. You may exile one of those cards. Then put
        // the rest on top of that library in any order." (Psychic Surgery), and "then exile one of
        // them" or "exile any number of those cards".
        (
            Taken::Choose(Choose {
                filter: Filter::Any,
                count: 1..,
                to: PutTo::Exile,
                different: None,
                ..
            }),
            LibraryRest::Top,
        ) if *top == 0
            && matches!(
                library,
                Some(crate::Players::ThatPlayer | crate::Players::Target(_))
            ) =>
        {
            Ok(())
        }
        _ if library.is_some()
            && !matches!(
                (take, rest),
                (Taken::ChooseRevealed(_), LibraryRest::Bottom(LibraryOrder::Random)) if *top == 0
            ) =>
        {
            Err(Malformed::Dig)
        }
        // The two piles are all the cards; the other pile may go to the graveyard, or to the
        // bottom of the library in any order for revealed/separated piles.
        (
            Taken::RevealedPiles { .. }
            | Taken::OneFromRevealedPileRestBottom { .. }
            | Taken::SeparatedBy { .. }
            | Taken::OpponentSeparatesPiles,
            rest,
        ) if *top > 0
            || !matches!(
                rest,
                LibraryRest::Graveyard | LibraryRest::Bottom(LibraryOrder::Any)
            ) =>
        {
            Err(Malformed::Dig)
        }
        (
            Taken::FaceDownPile { .. }
            | Taken::ExiledPiles { .. }
            | Taken::SearchOneOfTwoPiles { .. }
            | Taken::ExiledFaceDownPile { .. },
            rest,
        ) if *top > 0 || !matches!(rest, LibraryRest::Graveyard) => Err(Malformed::Dig),
        (
            Taken::ChooseThen(
                Choose {
                    filter: Filter::Any,
                    ..
                },
                _,
            ),
            _,
        ) if *top == 0 => Ok(()),
        // "A creature card and/or a land card": two picks that may each take nothing.
        (Taken::ChooseThen(first, then) | Taken::ChooseThenRevealed(first, then), _)
            if *top == 0 && first.up_to && then.up_to =>
        {
            Ok(())
        }
        // "If you don't" follows a choice that may take nothing, and both look at all the cards.
        (Taken::ChooseElse(first, otherwise), _) if *top > 0 || !first.up_to || otherwise.up_to => {
            Err(Malformed::Dig)
        }
        (Taken::ChooseThen(..) | Taken::ChooseThenRevealed(..), _) => Err(Malformed::NotYet(
            "a look with two picks whose first names a kind of card, or that puts cards on top",
        )),
        // The cards are taken from among those looked at, none kept back for the top.
        (
            Taken::ExiledOneOfEachType
            | Taken::OneOfEachCastNoncreatureType
            | Taken::OneOfEachColorPair
            | Taken::ChooseRevealed(_)
            | Taken::RandomRevealed { .. }
            | Taken::ChooseLooked(_),
            _,
        ) if *top > 0 => Err(Malformed::Dig),
        // Two or more kinds, with nothing kept on top.
        (Taken::OneOfEachThenOne { kinds, .. }, _) => {
            if *top == 0 && matches!(kinds, Filter::AnyOf([_, _, ..])) {
                Ok(())
            } else {
                Err(Malformed::Dig)
            }
        }
        // One card for each of two or more kinds, all to one place where nothing more is asked.
        (Taken::OneOfEach(filter, to), _) => {
            let kinds = matches!(filter, Filter::AnyOf([_, _, ..]));
            let place = matches!(
                to,
                PutTo::Battlefield { .. }
                    | PutTo::Hand { reveal: false }
                    | PutTo::BattlefieldOrHand {
                        only: crate::Types::NONE,
                        your_turn: false,
                        ..
                    }
            );
            if *top == 0 && kinds && place {
                Ok(())
            } else {
                Err(Malformed::Dig)
            }
        }
        // A card revealed is not revealed again, and none is offered the battlefield alone.
        (
            Taken::IntoHand(Amount::Divided { .. })
            | Taken::ChooseRevealed(Choose {
                to:
                    PutTo::BattlefieldOrHand { .. }
                    | PutTo::BattlefieldOrHandIf { .. }
                    | PutTo::Hand { reveal: true },
                ..
            }),
            _,
        ) => Err(Malformed::Dig),
        // Only a choice that may stop short has "with different powers", and only a quality
        // with one value for each card can differ.
        (Taken::Choose(choose) | Taken::ChooseRevealed(choose), _)
            if choose.different.is_some()
                && !(choose.up_to
                    && choose.count > 1
                    && matches!(choose.different, Some(Quality::Power | Quality::Name))) =>
        {
            Err(Malformed::Dig)
        }
        // Only a look's optional selection puts revealed matches back on top while the rest go
        // on the bottom, in the order printed (CR 401.4, CR 701.20a).
        (
            Taken::Choose(Choose {
                to: PutTo::RevealOnTop,
                up_to,
                ..
            }),
            rest,
        ) if !*up_to || *top > 0 || !matches!(rest, LibraryRest::Bottom(_)) => Err(Malformed::Dig),
        // The cards are revealed as they are chosen, and wait for the rest to leave.
        (
            Taken::Choose(Choose {
                to: PutTo::LandsTappedElseHand,
                up_to,
                ..
            }),
            _,
        ) if !*up_to || *top > 0 => Err(Malformed::Dig),
        // "You may put it onto the battlefield" offers one card.
        (
            Taken::Choose(Choose {
                count,
                to: PutTo::BattlefieldOrHand { .. } | PutTo::BattlefieldOrHandIf { .. },
                ..
            }),
            _,
        ) if *count != 1 => Err(Malformed::Dig),
        (
            Taken::Choose(Choose {
                to: PutTo::MayEnterMatchingElseHand(_),
                ..
            }),
            _,
        ) => Err(Malformed::Dig),
        (
            Taken::ChooseRevealed(Choose {
                count,
                up_to,
                filter,
                to: PutTo::MayEnterMatchingElseHand(_),
                ..
            }),
            _,
        ) if *count != 1 || *up_to || !matches!(filter, Filter::Any) => Err(Malformed::Dig),
        _ => Ok(()),
    }
}
