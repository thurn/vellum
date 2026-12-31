//! Triggers on cards exiled by what a player controls or put into a library or the command zone, on
//! milling batches and on the end of a vote.

use super::{Act, Acts, Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever a spell or ability [by] control causes one or more cards to be exiled from [from]
    /// library" ([`TriggerEvent::ExiledFromLibrary`]). It triggers once for each library that one
    /// event exiles cards from ([CR 603.2c]): "However, it can trigger repeatedly if one event
    /// contains multiple occurrences." The spell or ability causes what it does as it resolves, so
    /// cards exiled as a cost of casting or activating never trigger it. The trigger's player is the
    /// library's owner, and [`crate::Objects::Carried`] is the cards, found in exile alone. The
    /// Madcap Jester.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn exiled_from_library(by: Players, from: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::ExiledFromLibrary { by },
            Subject::A(Filter::Any),
        )
        .whose(from)
        .batched()
    }

    /// "Whenever one or more cards are put into exile from your hand or a spell or ability you
    /// control exiles one or more permanents from the battlefield"
    /// ([`TriggerEvent::ExiledFromHandOrByYou`]). All that is exiled at one time is one occurrence of
    /// the event, both halves of it together ([CR 603.2c]): "An ability triggers only once each time
    /// its trigger event occurs."
    ///
    /// The first half asks nothing of what exiled the cards: foretelling, a cost and a replaced
    /// discard count. The second half is of permanents, tokens among them, whoever controls them,
    /// that an instruction or a replacement effect of a spell or ability you control exiles. A
    /// permanent exiled to pay the cost of a spell or ability is not exiled by that spell or ability. "That many" is
    /// [`crate::Amount::Carried`], the number of objects that either half is about. Hero of Bretagard
    /// and Ranar the Ever-Watchful.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn exiled_from_hand_or_by_you() -> Trigger {
        Trigger::of(TriggerEvent::ExiledFromHandOrByYou, Subject::A(Filter::Any)).batched()
    }

    /// "Whenever one or more cards that `card` accepts are put into a library from anywhere"
    /// ([`TriggerEvent::PutIntoLibrary`]). Reordering cards already in a library does not
    /// trigger this.
    pub const fn put_into_library(card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoLibrary, Subject::A(card)).batched()
    }

    /// "Whenever [a card that `card` accepts] is put into the command zone from anywhere"
    /// ([`TriggerEvent::PutIntoCommandZone`]), once for each such card. The cards are matched after
    /// they have moved (see CR 603.6), so a permanent that leaves the battlefield in the same event
    /// doesn't trigger. A commander is put there by the choice of its owner ([CR 903.9a]): "its owner
    /// may put it into the command zone." Myth Unbound.
    ///
    /// [CR 903.9a]: https://yawgatog.com/resources/magic-rules/#R9039a
    pub const fn put_into_command_zone(card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoCommandZone, Subject::A(card))
    }

    /// "Whenever [whose] mill one or more cards" ([`TriggerEvent::MillsBatch`]): once per
    /// player per mill instruction in which at least one card was milled.
    pub const fn mills_batch(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::MillsBatch, Subject::A(Filter::Any))
            .whose(whose)
            .batched()
    }

    /// "Whenever players finish voting" ([`TriggerEvent::VotingFinished`]): once for each
    /// ballot, after its votes are revealed and before their results, even where "up to one" let
    /// every player vote for nothing. Its
    /// effect finds the voters with [`Players::VotingWithYou`]. Erestor of the Council.
    pub const fn voting_finished() -> Trigger {
        Trigger::of(TriggerEvent::VotingFinished, Subject::A(Filter::Any))
    }

    /// "Whenever [whose] open an Attraction" ([CR 701.51c]): "An ability which triggers whenever a
    /// player opens an Attraction triggers when that player puts an Attraction card onto the
    /// battlefield while performing the instruction in the above rule. If an effect prevents that
    /// Attraction from entering the battlefield or replaces entering the battlefield with another
    /// event, that ability doesn’t trigger." One put there in another way was not opened.
    ///
    /// [CR 701.51c]: https://yawgatog.com/resources/magic-rules/#R70151c
    pub const fn opens_attraction(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::OpenedAttraction, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] visit an Attraction" (see CR 701.52a): once for each one visited. Its
    /// object is the Attraction, its player the one who rolled, and its amount the result.
    pub const fn visits(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Visited, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll to visit your Attractions" ([CR 701.52a]): "To roll to visit your
    /// Attractions, roll a six-sided die." Once for each such roll, also one that visits nothing. The
    /// final result is [`crate::Amount::Carried`], as in "if you roll a 6", and any other roll of a
    /// die is none of these.
    ///
    /// [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
    pub const fn rolls_to_visit(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::VisitRoll, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] claim the prize of an Attraction" ([CR 702.159b]): "To claim the prize of an
    /// Attraction, perform the actions listed after the long dash." Once for each
    /// [`crate::Effect::claim_prize`] carried out, also where some of its actions did nothing. Its
    /// object is the Attraction, its player the one who claimed. The Most Dangerous Gamer.
    ///
    /// [CR 702.159b]: https://yawgatog.com/resources/magic-rules/#R702159b
    pub const fn claims_prize(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::ClaimedPrize, Subject::A(Filter::Any)).whose(whose)
    }

    /// Watches each card that `filter` accepts of those that `whose` mill, or with `batch` all of
    /// them together ([`Act::Milled`]).
    ///
    /// Without `batch` it is "whenever [whose] mills a nonland card" (Glowing One), once for each
    /// card, which is the ability's object if the ability names it. With `batch` it is "whenever
    /// one or more nonland cards are milled" (Mirelurk Queen), once for all that the players of
    /// one instruction mill, and the ability carries how many there were
    /// ([`crate::Amount::Carried`]). A batch has no object, and its player is the first in turn
    /// order who milled a matching card.
    pub const fn mills(whose: Players, filter: Filter, batch: bool) -> Trigger {
        let trigger = Trigger::of(
            TriggerEvent::Acts(Acts::of(Act::Milled)),
            Subject::A(filter),
        )
        .whose(whose);
        if batch { trigger.batched() } else { trigger }
    }

    /// "Whenever [whose] mill one or more [cards]": [`Trigger::mills_batch`] of a mill that put
    /// at least one card `filter` accepts into that player's graveyard or elsewhere.
    pub const fn mills_batch_of(whose: Players, filter: Filter) -> Trigger {
        Trigger::of(TriggerEvent::MillsBatch, Subject::A(filter))
            .whose(whose)
            .batched()
    }

    /// Whether this is a [`Trigger::mills_batch_of`] trigger that names some cards only.
    pub const fn is_of_some_cards_milled(&self) -> bool {
        matches!(self.event, TriggerEvent::MillsBatch)
            && !matches!(self.subject, Subject::A(Filter::Any))
    }

    /// Whether this is a [`Trigger::mills`] trigger.
    pub const fn is_of_milled_cards(&self) -> bool {
        matches!(self.event, TriggerEvent::Acts(acts) if acts.is_only(Act::Milled))
    }
}
