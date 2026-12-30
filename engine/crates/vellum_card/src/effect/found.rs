//! Where the cards a search finds go.

use super::{Amount, Condition, PutTo, Quality};
use crate::Players;
use crate::characteristics::Types;
use crate::counter::CounterKind;
use crate::filter::Stat;
use crate::ids::Zone;

/// Where a found card goes by its card type ([`Found::ByType`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ByType {
    /// The card types that send it to `matching`: it needs one of them.
    pub types: Types,
    pub matching: PutTo,
    pub otherwise: PutTo,
}

/// Where the cards a search finds go ([`Effect::Search`], [`Effect::SearchZones`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Found {
    /// Find one card of each of two kinds in the search filter's disjunction.
    /// Reveal the cards and put them into hand before shuffling.
    RevealOneOfEachToHand,
    /// Reveal cards with different names. An opponent chooses the indicated number
    /// for the graveyard and the rest enter tapped before the shuffle.
    DifferentNamesOpponentSplit { to_graveyard: u8 },
    /// [`Found::DifferentNamesOpponentSplit`] with the rest going to the searcher's hand: "Search
    /// your library for up to four land cards with different names and reveal them. An opponent
    /// chooses two of those cards. Put the chosen cards into your graveyard and the rest into
    /// your hand. Then shuffle." With no more than `to_graveyard` cards found, all of them go to
    /// the graveyard. Realms Uncharted.
    DifferentNamesOpponentSplitRestToHand { to_graveyard: u8 },
    /// [`Found::DifferentNamesOpponentSplitRestToHand`] whose chooser is the ability's first
    /// target: "Target opponent chooses two of those cards." Gifts Ungiven.
    DifferentNamesTargetSplitRestToHand { to_graveyard: u8 },
    /// "Search your library for exactly two [filter] cards that have different names. If you do,
    /// reveal those cards. An opponent chooses one of them. Put the chosen card into your hand
    /// and the other into your graveyard, then shuffle." The searcher finds two such cards or
    /// none ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)). The count of the
    /// search is 2. Burning-Rune Demon.
    DifferentNamesOpponentSplitToHand,
    /// "Search your library and graveyard for up to [count] [filter] cards with different names
    /// and reveal them. An opponent chooses [`to_library`] of those cards. Shuffle the chosen
    /// cards into your library and put the rest onto the battlefield." With no more than
    /// `to_library` found, all of them are shuffled in. Ecological Appreciation.
    DifferentNamesOpponentShuffle { to_library: u8 },
    /// "Search your library for up to [count] [filter] cards with different names and exile
    /// them. An opponent chooses [`to_library`] of those cards. Shuffle that card into your
    /// library." The cards left in exile are [`Objects::Those`](crate::Objects::Those) to the
    /// next instruction. With no more than `to_library` found, all of them are shuffled in.
    /// Emergent Ultimatum.
    DifferentNamesExileOpponentShuffles { to_library: u8 },
    /// "Search your library for up to two basic land cards that share a land type, put them onto
    /// the battlefield tapped, then shuffle." The first card narrows the next pick to cards
    /// sharing at least one land subtype (see CR 205.3i). None or one may be found (see CR
    /// 701.23b). Myriad Landscape.
    TappedSharingLandType,
    /// "Search your library for up to [count] [filter] cards with different names, put them onto
    /// the battlefield tapped, then shuffle." Two cards have different names when they have none
    /// in common (see CR 201.2b). One card may be found, or none (see CR 701.23b).
    DifferentNamesOntoBattlefieldTapped,
    /// [`Found::DifferentNamesOntoBattlefieldTapped`] for cards that enter untapped:
    /// "Search your library for up to [count] [filter] cards with different names, put them
    /// onto the battlefield, then shuffle." Deathbellow War Cry.
    DifferentNamesOntoBattlefield,
    /// "Search your library for up to [count] [filter] cards that each have different names,
    /// reveal them, put them into your hand, then shuffle", as Tiamat does. Names are compared
    /// as [`Found::DifferentNamesOntoBattlefieldTapped`] compares them (see CR 201.2b), and the
    /// player may find fewer, or none (see CR 701.23b).
    DifferentNamesRevealToHand,
    /// "Search your library for [count] [filter] cards and reveal them. If you reveal
    /// [`required`] cards with different names, choose one of them at random and put that card
    /// into your hand. Shuffle the rest into your library." With fewer names than that, every
    /// card is shuffled back. Signal the Clans.
    RandomDistinctToHand { required: u8 },
    /// "Search your library for any number of [filter] cards with total mana value [total] or
    /// less, put them onto the battlefield, then shuffle", as Protean Hulk does. Each pick
    /// offers only the cards whose `stat` still fits beside those found, so a card of mana value
    /// 0 always fits, and all of them enter at once. The player may find fewer or none
    /// (see CR 701.23b). The count of the search is `Fixed(u8::MAX)`, "any number".
    OntoBattlefieldUpToTotal { stat: Stat, total: u8 },
    /// The following instruction handles the shuffle, even if the search found nothing.
    OntoBattlefieldTappedWithoutShuffle,
    /// [`Found::OntoBattlefieldTappedWithoutShuffle`] for cards that enter untapped.
    OntoBattlefieldWithoutShuffle,
    /// Leave the found card(s) in the library without moving them or shuffling, so a following
    /// instruction can move them (as [`Objects::Those`](crate::Objects::Those)) and then
    /// shuffle. The player may find nothing (see CR 701.23b). A card that is one of
    /// [`Objects::Those`](crate::Objects::Those) as the search begins isn't found again. When this
    /// search, or an offer of it, is all that an [`Effect::ForEachObject`](crate::Effect::ForEachObject) does for each
    /// object, `Those` holds the cards of the earlier searches too, so "For each creature you control,
    /// you may search your library for ..." finds a different card each time.
    KeepWithoutShuffle,
    /// "Put that card onto the battlefield attached to [this], then shuffle", as Light-Paws,
    /// Emperor's Voice does with an Aura. An Aura that can't be attached to the source, or a
    /// source that has left the battlefield, leaves the card where it is (see CR 303.4i).
    OntoBattlefieldAttachedToThis,
    /// "Put it onto the battlefield attached to target creature": attached to the ability's
    /// first target. An Aura that can't be attached to it stays where it is (see CR 303.4i).
    /// Arachnus Spinner.
    OntoBattlefieldAttachedToTarget,
    /// "Put it onto the battlefield attached to that player, then shuffle", as Curse of
    /// Misfortunes does with a Curse. An Aura that can't be attached to the player, or with no
    /// such player, leaves the card where it is (see CR 303.4i).
    OntoBattlefieldAttachedToPlayer(Players),
    /// "Put that card into your hand", without revealing it
    /// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)): "If the effect that
    /// contains the search instruction doesn't also contain instructions to reveal the found
    /// card(s), then they're not revealed."
    ToHand,
    /// "Put it into your hand", as [`Found::ToHand`] does: the card is not revealed. Newer
    /// Oracle text says "it" where older text says "that card", as Sidisi, Undead Vizier and
    /// Wishclaw Talisman do beside Demonic Tutor's "put that card into your hand".
    ItToHand,
    /// "Reveal it, put it into your hand"
    /// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)).
    RevealToHand,
    /// "Reveal it, put it into your hand or graveyard, then shuffle": the searcher chooses which as
    /// the instruction is followed ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)),
    /// once every player has seen the card. A search for one card in one library alone. Dina's
    /// Guidance.
    RevealToHandOrGraveyard,
    /// "Put it onto the battlefield", under the control of the player searching
    /// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)).
    OntoBattlefield,
    /// "Put that card onto the battlefield", as [`Found::OntoBattlefield`] does. Oracle text
    /// says "that card" on some cards and "it" on others with no rule between them: Magda,
    /// Brazen Outlaw and Steelshaper's Gift say "that card" beside Natural Order's "it".
    ThatCardOntoBattlefield,
    /// "Put it onto the battlefield tapped", under the control of the player searching
    /// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)).
    OntoBattlefieldTapped,
    /// "They each put one of those cards onto the battlefield tapped under your control and the
    /// rest onto the battlefield tapped under their control": the player searching names the one
    /// card that enters under the ability's controller, and one card found is that card. Said
    /// only of a search done for each player (`for_each_player`), whose cards all enter at once.
    OntoBattlefieldTappedOneUnderYou,
    /// "Put that card into your graveyard, then shuffle."
    IntoGraveyard,
    /// "Then shuffle and put that card on top." The card stays hidden and is set
    /// aside from the shuffle (see CR 701.24b).
    OnTopAfterShuffle,
    /// "Reveal it, then shuffle and put that card on top" (see CR 701.23e and CR 701.24b).
    RevealOnTopAfterShuffle,
    /// "Exile them", face up, as Ugin, Eye of the Storms' "Search your library for any
    /// number of colorless nonland cards, exile them, then shuffle" and Surgical Extraction's
    /// search.
    Exile,
    /// "Search [zones] for all cards [with a quality] and exile them", as Shimian Specter
    /// does: [`Found::Exile`] with no choice about the cards in a public zone. Those in a
    /// hidden zone need not be found
    /// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)). For a search of
    /// several zones only.
    ExileAll,
    /// "Exile it", face up, and a later ability of the same object names "the exiled card", as
    /// Hoarding Dragon's "search your library for an artifact card, exile it, then shuffle".
    /// The card is linked to the ability's source ([CR 607.2a]): "The second ability refers
    /// only to cards in the exile zone that were put there as a result of an instruction to
    /// exile them in the first ability."
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExileWithThis,
    /// [`Found::ExileWithThis`] for cards that have different names, as Omenpath Journey's
    /// "search your library for up to five land cards that have different names, exile them".
    /// Names are compared as [CR 201.2b] says: "Those objects have different names only if
    /// each of them has at least one name and no two objects in that group have a name in common."
    ///
    /// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
    DifferentNamesExileWithThis,
    /// "Put one [first] and the other [rest]", as Cultivate's "put one onto the battlefield
    /// tapped and the other into your hand": the searcher chooses which found card goes to
    /// `first`, and the others go to `rest`. One card found goes to `first`.
    Split { first: PutTo, rest: PutTo },
    /// [`Found::Split`] with the first `count` cards going to `first`, as Viewpoint
    /// Synchronization's "put two of them onto the battlefield tapped and the other into your
    /// hand". With no more than `count` cards found, all of them go to `first`, together.
    SplitMany {
        count: u8,
        first: PutTo,
        rest: PutTo,
    },
    /// "Exile it face down", as Beseech the Mirror's search does
    /// ([CR 406.3](https://yawgatog.com/resources/magic-rules/#R4063)): "if a player is
    /// instructed to look at a card and then exile it face down, ... that player may continue
    /// to look at that card until it leaves the exile zone". The card is linked to the ability's
    /// source, as with [`Found::ExileWithThis`], so a later ability of the same object can name
    /// "the exiled card" (The Creation of Avacyn).
    ExileFaceDown,
    /// "Put it onto the battlefield tapped with a stun counter on it": the permanent enters
    /// tapped and with these counters, there as it enters ([CR 122.6]): "This refers to
    /// putting counters on that object while it's on the battlefield and also to an object
    /// that's given counters as it enters the battlefield." Magmatic Hellkite.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    TappedWithCounters { kind: CounterKind, count: u8 },
    /// "Put that card onto the battlefield with an additional +1/+1 counter on it":
    /// [`Found::TappedWithCounters`] for a card that enters untapped. The counters are added to
    /// any it enters with of its own ([CR 122.6]). Neoform.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    OntoBattlefieldWithCounters { kind: CounterKind, count: u8 },
    /// "Put it onto the battlefield with X additional +1/+1 counters on it": the card enters
    /// untapped under the searcher's control with `count` more of these counters, an amount read
    /// before it moves. A count of 0 gives none. A search of several zones may say it too.
    /// Vision Quest.
    OntoBattlefieldWithCounted {
        kind: CounterKind,
        count: &'static Amount,
    },
    /// "Search your library for a black card, a green card, and a blue card. Put those cards
    /// into your graveyard": up to one card for each kind of the search filter's
    /// [`Filter::AnyOf`](crate::filter::Filter::AnyOf), all in one search. One card fills one
    /// place, also when it is of two kinds, and the player may find fewer ([CR 701.23b]):
    /// "that player isn't required to find some or all of those cards". Lotuslight Dancers.
    ///
    /// [CR 701.23b]: https://yawgatog.com/resources/magic-rules/#R70123b
    OneOfEach(PutTo),
    /// "Reveal it. Put it onto the battlefield if its mana value is 2 or less. Otherwise, put
    /// it into your hand": each card found is revealed and goes to `then` if its mana value
    /// in the library, where X in its cost is 0, is at most `mana_value_at_most`, and to
    /// `otherwise` if not. The player may find nothing ([CR 701.23b]): "that player isn't required to find
    /// some or all of those cards". Guidelight Pathmaker.
    ///
    /// [CR 701.23b]: https://yawgatog.com/resources/magic-rules/#R70123b
    Sorted {
        mana_value_at_most: i8,
        then: PutTo,
        otherwise: PutTo,
    },
    /// "Search your library for a creature or land card and reveal it. Put it onto the
    /// battlefield tapped if it's a land card. Otherwise, put it into your hand. Then
    /// shuffle." The card is revealed
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card,
    /// show that card to all players for a brief time."), then goes where its types say. A
    /// land creature card is a land card. Only a library is searched. Archdruid's Charm.
    ByType(ByType),
    /// "Search your library for a card. If it's an artifact card, you may put it onto the
    /// battlefield. Otherwise, put that card into your hand. Then shuffle.": the searcher is asked
    /// about a card of one of these card types, and one kept back, one of another type and one that
    /// can't enter go to the hand, as [`PutTo::BattlefieldOrHand`] says of a look. The card is not
    /// revealed (see CR 701.23e). A search for one card in one library alone. Treasure Chest.
    MayEnterElseHand(Types),
    /// "Search your library for a basic land card and reveal it. You may put that card onto the
    /// battlefield tapped if [condition]. Otherwise, put that card into your hand. Then shuffle."
    /// The found card is revealed ([CR 701.20a]) and the condition is checked before entry; if it
    /// holds, the searcher may put the card onto the battlefield tapped, and otherwise (or if
    /// declined) it goes to its owner's hand. A search for one card in one library alone.
    /// Ruin in Their Wake.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    MayEnterTappedIfElseHand(&'static Condition),
    /// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
    /// You may put that card onto the battlefield instead of putting it into your hand if
    /// [condition].": [`Found::MayEnterTappedIfElseHand`] for a card that enters untapped. The
    /// condition is read as the card would be put into the hand. A search for one card in one
    /// library alone. Caravan Vigil.
    MayEnterInsteadOfHandIf(&'static Condition),
    /// "Search your library for a creature card, reveal it, put it into your hand, then shuffle.
    /// If [condition] and the revealed card is [filter], put that card onto the battlefield
    /// instead of putting it into your hand.": no choice, unlike
    /// [`Found::MayEnterInsteadOfHandIf`]. The search itself takes any card of its own filter. The
    /// filter may read the creature type chosen as the spell was cast
    /// ([`Filter::Chosen`](crate::filter::Filter::Chosen)), and with none chosen no card is of the
    /// chosen type ([CR 607.2d]): "The second ability refers only to a choice made as a result of
    /// the first ability." A search for one card in one library alone. Celestial Reunion.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    EntersInsteadOfHandIf {
        condition: &'static Condition,
        filter: &'static crate::filter::Filter,
    },
    /// "Exile them. That player shuffles, then draws a card for each card exiled from their
    /// hand this way": the cards found are exiled, and the number of the search is how many
    /// of them left their owner's `from` for exile, which the next instruction reads as
    /// [`crate::Amount::ThatMany`]. Only a search of several zones finds these. Deadly
    /// Cover-Up.
    ExileCounting { from: Zone },
    /// "Search your library for up to [count] [filter] cards with different [quality]s and
    /// reveal them. An opponent chooses [shuffle] of those cards. Shuffle the chosen cards
    /// into your library and put the rest into your hand." Threats Undetected.
    DifferentQualityOpponentShuffles { quality: Quality, shuffle: u8 },
}

impl Found {
    /// The condition a found card's destination reads, where it has one.
    pub const fn condition(self) -> Option<&'static Condition> {
        if let Found::MayEnterTappedIfElseHand(condition)
        | Found::MayEnterInsteadOfHandIf(condition)
        | Found::EntersInsteadOfHandIf { condition, .. } = self
        {
            Some(condition)
        } else {
            None
        }
    }

    /// The number of counters a found card enters with, where it is counted.
    pub const fn counters(self) -> Option<&'static Amount> {
        if let Found::OntoBattlefieldWithCounted { count, .. } = self {
            Some(count)
        } else {
            None
        }
    }

    /// What a found card's destination asks of the card itself, where it asks something.
    pub const fn placed_filter(&self) -> Option<&crate::filter::Filter> {
        if let Found::EntersInsteadOfHandIf { filter, .. } = self {
            Some(filter)
        } else {
            None
        }
    }

    /// The players a found card is put onto the battlefield attached to, where it names some.
    pub const fn attached_to(&self) -> Option<&Players> {
        if let Found::OntoBattlefieldAttachedToPlayer(players) = self {
            Some(players)
        } else {
            None
        }
    }

    /// Whether what a search finds may go onto the battlefield.
    pub const fn may_enter_battlefield(self) -> bool {
        matches!(
            self,
            Found::OntoBattlefield
                | Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_)
                | Found::EntersInsteadOfHandIf { .. }
                | Found::OntoBattlefieldAttachedToThis
                | Found::OntoBattlefieldAttachedToTarget
                | Found::OntoBattlefieldAttachedToPlayer(_)
                | Found::ThatCardOntoBattlefield
                | Found::OntoBattlefieldTapped
                | Found::OntoBattlefieldTappedOneUnderYou
                | Found::TappedWithCounters { .. }
                | Found::OntoBattlefieldWithCounted { .. }
                | Found::OntoBattlefieldWithCounters { .. }
                | Found::OntoBattlefieldTappedWithoutShuffle
                | Found::OntoBattlefieldWithoutShuffle
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOpponentShuffle { .. }
                | Found::TappedSharingLandType
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesOntoBattlefield
                | Found::OntoBattlefieldUpToTotal { .. }
                | Found::Split {
                    first: PutTo::Battlefield { .. },
                    ..
                }
                | Found::Split {
                    rest: PutTo::Battlefield { .. },
                    ..
                }
                | Found::SplitMany {
                    first: PutTo::Battlefield { .. },
                    ..
                }
                | Found::SplitMany {
                    rest: PutTo::Battlefield { .. },
                    ..
                }
                | Found::Sorted {
                    then: PutTo::Battlefield { .. },
                    ..
                }
                | Found::Sorted {
                    otherwise: PutTo::Battlefield { .. },
                    ..
                }
                | Found::ByType(
                    ByType {
                        matching: PutTo::Battlefield { .. },
                        ..
                    } | ByType {
                        otherwise: PutTo::Battlefield { .. },
                        ..
                    }
                )
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Found, PutTo};

    #[test]
    fn a_split_that_sends_cards_to_the_battlefield_says_so() {
        const ONTO: PutTo = PutTo::Battlefield { tapped: true };
        const HAND: PutTo = PutTo::Hand { reveal: false };
        for (first, rest, enters) in [(ONTO, HAND, true), (HAND, ONTO, true), (HAND, HAND, false)] {
            assert_eq!(Found::Split { first, rest }.may_enter_battlefield(), enters);
            let two = Found::SplitMany {
                count: 2,
                first,
                rest,
            };
            assert_eq!(two.may_enter_battlefield(), enters);
        }
    }
}
