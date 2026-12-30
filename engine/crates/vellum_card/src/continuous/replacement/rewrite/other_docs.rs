//! The full rules of the variants of [`Rewrite`](super::Rewrite)
//! about zone changes, draws, tokens, counters and other events,
//! one section for each variant. The module holds no code.
//!
//! # `ExileLinked`
//!
//! The object is exiled instead, linked to the permanent with the ability as
//! [`crate::Effect::ExileLinked`] links a card, so that another ability of it finds "the
//! cards exiled with" it ([CR 607.2a]): "The second ability refers only
//! to cards in the exile zone that were put there as a result of an instruction to exile
//! them in the first ability." Then the ability's [`body`](crate::Ability::body) is done,
//! once for each object exiled, with "you" the permanent's controller: "exile it and you gain 2
//! life". The body asks nothing. It is done although the permanent leaves at the same time.
//! The Darkness Crystal.
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//!
//! # `ExileThenTrigger`
//!
//! "Exile it instead. When you do, [effect]": the object is exiled, and the face's reflexive
//! ability at this place then triggers, once for each object this replacement exiled
//! ([CR 603.12]). One that another replacement applied to instead triggers nothing
//! ([`Replacement::exiles_dying_then`]). Head of the Hunt.
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//!
//! # `ExileUntilNextEndStep`
//!
//! "Exile it instead. Return it to the battlefield under its owner's control at the beginning of
//! the next end step": the object is exiled, and the face's delayed ability at this place then
//! waits, one for each permanent this replacement exiled, about the card it became
//! ([CR 603.7a]): "Delayed triggered abilities are created during the resolution of spells or
//! abilities, as the result of a replacement effect being applied". A token ceases to exist in
//! exile, so none waits for it. For a replacement that a resolved spell or ability leaves behind
//! ([`Replacement::exiles_dying_until_end_step`]). Cosmic Intervention.
//!
//! [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
//!
//! # `Dredge`
//!
//! Dredge N ([`Replacement::dredge`]): its owner may mill N cards instead of drawing, if
//! their library has at least N, and the card returns from their graveyard to their
//! hand. It works only from its owner's graveyard and is optional, so it is a choice even
//! when it is the only replacement of the draw.
//!
//! # `Plus`
//!
//! Adds N to the replaced number (cards drawn, tokens created, counters placed or damage
//! dealt): "that many plus one" is 1 (Hardened Scales, Chatterfang), "that much damage
//! plus 2" is 2 (Torbran, Thane of Red Fell).
//!
//! # `DrawFromBottom`
//!
//! The draw still happens, but takes the bottom card of the library
//! ([`Replacement::draws_from_bottom`]). It competes with no other replacement of the draw:
//! it says only where a card that is drawn comes from.
//!
//! # `OneThenChangeRule`
//!
//! One counter is put, however many would be ([`Replaced::Counters`] of a player), and the
//! ability's [`body`](crate::Ability::body), a rule change for "you", starts: "If you would get
//! one or more poison counters, instead you get one poison counter and you can't get additional
//! poison counters this turn." Melira, the Living Cure.
//!
//! # `PlusToken`
//!
//! Creates this token beside the tokens an effect would create ([`Replaced::Tokens`]):
//! "those tokens plus a 1/1 green Frog creature token are created instead"
//! ([`Replacement::plus_token`]). The card lists the token among those it creates
//! ([`crate::CardDef::tokens`]).
//!
//! # `PlusTokenTo`
//!
//! [`Rewrite::PlusToken`], but only where a token of one of these card types is among those
//! that would be created, as Worldwalker Helm's "one or more artifact tokens"
//! ([`Replacement::plus_token_to`]).
//!
//! # `MayCreateInstead`
//!
//! "You may instead create that many [tokens] or that many [tokens]"
//! ([`Replacement::may_create_instead`]), a replacement of token creation
//! ([`Replaced::Tokens`]).
//!
//! # `CreateInstead`
//!
//! The replaced tokens are not created, and that many of this one are
//! ([`Replacement::creates_instead`]): a mandatory replacement ([CR 614.1a]).
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! # `AtLeast`
//!
//! Raises the damage ([`Replaced::Damage`]) to an amount read for the replacement's source:
//! "If a red source you control would deal an amount of noncombat damage less than [this]'s
//! power to an opponent, that source deals damage equal to [this]'s power instead." It
//! applies only to damage below the amount, never to 0 damage ([CR 120.8]): "If a source
//! would deal 0 damage, it does not deal damage at all." Ojer Axonil, Deepest Might.
//!
//! [CR 120.8]: https://yawgatog.com/resources/magic-rules/#R1208
//!
//! # `ForEach`
//!
//! "As this enters, [take `action`] with any number of [objects `filter` accepts]. It
//! enters with `per` +1/+1 counters on it for each one": devour sacrifices permanents and
//! amplify reveals cards from the hand ([`EntryAction`]). [`EntryAction::Process`] adds the
//! counters once, and [`EntryAction::RemoveAllCounters`] for each counter removed.
//!
//! # `MayCreateCopiesOf`
//!
//! "You may instead create that many tokens that are copies of [the object]", a
//! replacement of token creation ([`Replaced::Tokens`]). Its controller chooses as the
//! tokens would be created
//! ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
//! word 'instead' are replacement effects."
//!
//! # `FirstTokensAsChosenCopies`
//!
//! "You may instead choose a [permanent the filter accepts] other than [this] and create that
//! many tokens that are copies of [it]", for the first tokens of each of your own turns
//! ([`Replacement::first_tokens_as_chosen_copies`]).
//!
//! # `RevealAndShuffleIntoLibrary`
//!
//! The object is revealed and shuffled into its owner's library instead
//! ([`Replacement::this_shuffled_instead`]). It is revealed only from a zone where its
//! owner alone could see it ([CR 701.20a]): "To reveal a card, show that card to all
//! players for a brief time." Its owner shuffles once after the move, however many cards
//! of one move went there this way.
//!
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `MayToLibraryTop`
//!
//! "You may put it on top of its owner's library instead"
//! ([`Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP`]). Of several that one move puts there, the
//! owner chooses the order and doesn't reveal it (see CR 401.4).
//!
//! # `RevealAndPutOnBottom`
//!
//! The object is revealed and put on the bottom of its owner's library instead
//! ([`Replacement::put_on_bottom`]). Of several that one move puts there, the owner chooses
//! the order and doesn't reveal it ([CR 401.4]).
//!
//! [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
//!
//! # `EffectDiscardToTop`
//!
//! Offer a top-of-library destination for discards caused by an effect
//! ([`Replacement::EFFECT_DISCARD_TO_LIBRARY_TOP`]). The card is not revealed, and a
//! discard that pays a cost is not offered it.
//!
//! # `MayAddCounter`
//!
//! "You may have this permanent enter with an additional [kind] counter on it", and if its
//! controller doesn't, it gains the keywords `otherwise` for as long as it stays on the
//! battlefield. Riot is a +1/+1 counter or haste ([CR 702.136a]): "“Riot” means “You may
//! have this permanent enter with an additional +1/+1 counter on it. If you don't, it gains
//! haste.”" Unleash's first ability is a +1/+1 counter or nothing ([CR 702.98a]): "“Unleash”
//! means “You may have this permanent enter with an additional +1/+1 counter on it” and
//! “This permanent can't block as long as it has a +1/+1 counter on it.”" Ghor-Clan
//! Wrecker and Burning-Tree Vandal have riot; Dead Reveler and Rakdos Cackler have unleash.
//! The choice is made before the permanent enters (see CR 614.12a).
//!
//! [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
//! [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
//!
//! # `BecomesDay`
//!
//! "If it's neither day nor night, it becomes day as this creature enters": the game
//! gets the day designation as the permanent enters, which it never does once it is day
//! or night (see CR 732.2). Becoming day for the first time is no change from night, so
//! "whenever day becomes night or night becomes day" does not trigger (Firmament Sage's
//! ruling). Firmament Sage and Brimstone Vandal have it.
//!
//! # `LookAtHand`
//!
//! "As this enters, look at an opponent's hand": the permanent's controller looks at the
//! hand of one of these players, whom they choose if there are more than one, before the
//! permanent enters and before a value it chooses with a later ability of its face
//! ([CR 614.12a]): "If a replacement effect that modifies how a permanent enters the
//! battlefield requires a choice, that choice is made before the permanent enters the
//! battlefield." Only that player sees the cards ([CR 701.20e]): "Some effects instruct a
//! player to look at one or more cards. Looking at a card follows the same rules as
//! revealing a card, except that the card is shown only to the specified player."
//! Arachne, Psionic Weaver has it.
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
//! [CR 701.20e]: https://yawgatog.com/resources/magic-rules/#R70120e
//!
//! # `NameFromHands`
//!
//! Reveal those hands and choose one qualifying revealed card's name as this enters. The
//! permanent remembers the name as [`Rewrite::Choose`] of a card name does, and none where no
//! card qualifies ([CR 614.1c], [`Replacement::name_from_hands_as_enters`]).
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//!
//! # `PutCounterOnControlled`
//!
//! As this enters, put one counter on a matching permanent you control if able: a choice
//! made before entry among the permanents already there, with no target (see CR 614.12a).
//! Phylactery Lich.
//!
//! # `Also`
//!
//! "As this creature transforms into [name], [do something]": the event happens, and the
//! ability's [`body`](crate::Ability::body) is done with it. The body is an instruction that
//! asks nothing, and "you" is the permanent's controller. Sephiroth, One-Winged Angel's "you
//! get an emblem". "As this creature enters, turn [permanents] face down" says the same of a
//! permanent's own entering ([`Replaced::ThisEnters`]), with [`crate::Effect::TurnFaceDown`]
//! as its whole body: Ixidron.
//!
//! # `ExtraPlanarDie`
//!
//! "Roll one extra planar die and ignore one result" ([`Replacement::extra_planar_die`]). It
//! rewrites planar dice alone, which no supported format rolls (see CR 901.3), never
//! ordinary dice.
//!
//! # `AttachToChosenPlayer`
//!
//! "As this permanent transforms into [name], attach it to a player" ([CR 701.27i]):
//! its controller chooses a player it can enchant, who is not targeted
//! ([`Replaced::ThisTransforms`]). Curse of Leeches.
//!
//! [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
//!
//! # `BecomeCopyOf`
//!
//! "As this creature transforms into [name], it becomes a copy of [one of `of`], except ..."
//! ([CR 707.9]): its controller chooses one of the objects as it transforms, and `except` is
//! an exception of the face ([`crate::Face::excepts`]). With none, it copies nothing. The
//! ability's [`body`](crate::Ability::body), which asks nothing, is done either way.
//! Olag, Ludevic's Hubris.
//!
//! [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079
//!
//! # `ShuffleIntoLibrary`
//!
//! Its owner shuffles the object into their library instead
//! ([`Replacement::shuffled_entering_from_exile`]). Each owner shuffles once, however many
//! objects of one move go there this way. Nothing is revealed for it, as every player saw the
//! object in exile or on the stack.

#[cfg(doc)]
use super::super::{EntryAction, Replaced, Replacement};
#[cfg(doc)]
use super::Rewrite;
