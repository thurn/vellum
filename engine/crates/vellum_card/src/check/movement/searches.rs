//! The searches that the engine cannot say.

use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::Found;
use crate::effect::PutTo;
use crate::effect::Quality;
use crate::effect::Revealed;
use crate::filter::Filter;
use crate::ids::Zone;

/// Whether `effect` is a search that asks what no search can do: one card of each of two or
/// more kinds (at most 32) names as many kinds as cards, a found card that arrives some way
/// attacks nothing, and only a search of a library finds these.
#[allow(clippy::wildcard_enum_match_arm, reason = "only searches ask this")]
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each search that can't be said"
)]
pub(in crate::check) const fn unsayable_search(effect: &Effect) -> bool {
    match effect {
        Effect::Search {
            filter,
            count,
            found: Found::RevealOneOfEachToHand,
            ..
        } => !matches!((filter, count), (Filter::AnyOf([_, _]), Amount::Fixed(2))),
        Effect::Search {
            filter,
            count,
            found: Found::OneOfEach(to),
            ..
        } => {
            if let (Filter::AnyOf(kinds), Amount::Fixed(n)) = (filter, count) {
                !(kinds.len() >= 2
                    && kinds.len() <= u32::BITS as usize
                    && (*n as usize) == kinds.len()
                    && matches!(to, PutTo::Graveyard | PutTo::Hand { .. } | PutTo::Battlefield { .. }))
            } else {
                true
            }
        }
        // "Exactly two cards".
        Effect::Search {
            count,
            found: Found::DifferentNamesOpponentSplitToHand,
            ..
        } => !matches!(count, Amount::Fixed(2)),
        // "A card named [first] and/or a card named [second]", put onto the battlefield, and
        // "a card named [first], [second], and [third]" or "a basic land card and a card named
        // [second]", put into the searcher's hand.
        Effect::SearchZones {
            zones: [Zone::Library, Zone::Graveyard],
            filter: Filter::AnyOf([_, _]),
            count: Amount::Fixed(2),
            found: Found::OneOfEach(PutTo::Hand { reveal: true }),
            either: false,
            ..
        }
        | Effect::SearchZones {
            zones: [Zone::Library, Zone::Graveyard],
            filter: Filter::AnyOf([_, _, _]),
            count: Amount::Fixed(3),
            found: Found::OneOfEach(PutTo::Hand { reveal: true }),
            either: false,
            ..
        }
        | Effect::SearchZones {
            zones: [Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::AnyOf([_, _]),
            count: Amount::Fixed(2),
            found: Found::OneOfEach(PutTo::Battlefield { .. }),
            either: true,
            ..
        } => false,
        // One card to the first place is `Found::Split`, and a search that can find no more than go
        // there never splits.
        Effect::Search {
            found: Found::SplitMany { count: first, .. },
            count,
            ..
        }
        | Effect::SearchZones {
            found: Found::SplitMany { count: first, .. },
            count,
            ..
        } => *first < 2 || matches!(count, Amount::Fixed(n) if *n <= *first),
        Effect::SearchZones {
            found:
                Found::DifferentQualityOpponentShuffles { .. }
                | Found::RevealOneOfEachToHand
                | Found::RandomDistinctToHand { .. }
                | Found::OneOfEach(_)
                | Found::OntoBattlefieldUpToTotal { .. }
                | Found::Sorted { .. }
                | Found::ByType(_)
                | Found::RevealToHandOrGraveyard
                | Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_)
                | Found::EntersInsteadOfHandIf { .. }
                | Found::TappedWithCounters { .. }
                | Found::OntoBattlefieldWithCounters { .. }
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOpponentSplitRestToHand { .. } | Found::DifferentNamesTargetSplitRestToHand { .. }
                | Found::DifferentNamesOpponentSplitToHand
                | Found::TappedSharingLandType
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesOntoBattlefield
                | Found::DifferentNamesRevealToHand
                | Found::DifferentNamesExileWithThis
                | Found::OntoBattlefieldTappedWithoutShuffle
                | Found::OntoBattlefieldWithoutShuffle
                // Only a library search attaches what it finds to a player.
                | Found::OntoBattlefieldAttachedToPlayer(_),
            ..
        }
        // One question, about one card.
        | Effect::Search {
            found:
                Found::RevealToHandOrGraveyard
                | Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_)
                | Found::EntersInsteadOfHandIf { .. },
            count: Amount::Fixed(0 | 2..),
            ..
        }
        // The count of cards exiled from one zone is a search of several.
        | Effect::Search {
            found: Found::ExileCounting { .. },
            ..
        }
        // Cards are told apart by power alone so far.
        | Effect::Search {
            found:
                Found::DifferentQualityOpponentShuffles {
                    quality:
                        Quality::CardType
                        | Quality::PermanentType
                        | Quality::BasicLandType
                        | Quality::CreatureType
                        | Quality::Color
                        | Quality::Name
                        | Quality::CounterKind
                        | Quality::Controller
                        | Quality::ManaValue
                        | Quality::ColorPair
                        | Quality::ManaCost
                        | Quality::PlaneswalkerType,
                    ..
                },
            ..
        }
        // The count is the instruction's own.
        | Effect::RevealUntilCounted {
            then: Revealed {
                matches: 0 | 2..,
                ..
            },
            ..
        }
        // A reveal until no card is accepted would reveal the whole library for nothing.
        | Effect::RevealUntil {
            then: Some(Revealed { matches: 0, .. }),
            ..
        } => true,
        _ => false,
    }
}
