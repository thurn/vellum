//! The full rules of the variants of [`Rewrite`](super::Rewrite)
//! about how a permanent enters or untaps,
//! one section for each variant. The module holds no code.
//!
//! # `EntersTappedUnlessYouControl`
//!
//! It enters tapped unless its controller controls N or more permanents that the filter
//! accepts, read for that controller. It checks as the permanent enters, before it is on
//! the battlefield, so every permanent it counts is another one, and a permanent entering
//! at the same time is not counted.
//!
//! # `EntersUnless`
//!
//! As it would enter, its controller pays `cost` instead, or may if `may`; if they don't
//! or can't, it is put into its owner's graveyard and never enters
//! ([`Replacement::enters_unless`]).
//!
//! # `EntersWithCountersAs`
//!
//! [`Rewrite::EntersWithCounters`], and it is the given creature type in addition to its
//! other types for as long as it stays on the battlefield ([CR 614.1c]). Master Biomancer.
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//!
//! # `EntersWithCountersAnd`
//!
//! [`Rewrite::EntersWithCounters`], and it enters with the given keywords for as long as it
//! stays on the battlefield ([CR 614.1c], [`Replacement::enters_with_counters_and`]).
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//!
//! # `EntersWithCountersAndAbility`
//!
//! [`Rewrite::EntersWithCounters`], and it enters with an ability its face lists, for as long
//! as it stays on the battlefield ([CR 614.1c],
//! [`Replacement::enters_with_counters_and_ability`]).
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//!
//! # `Choose`
//!
//! Its controller chooses a value of this kind as it enters, which the permanent
//! remembers ([`Replacement::choose_as_enters`]). With a filter, the kind is a card name
//! and only the names of cards the filter accepts are offered
//! ([`Replacement::choose_name_as_enters_among`]), or the kind is a card type or a creature
//! type and only those the filter names are ([`Replacement::creature_type_from`]). So it is of a
//! color or a basic land type ([`Replacement::choose_as_enters_among`]).
//!
//! # `ChooseByOpponent`
//!
//! An opponent its controller picks chooses a value of this kind as it enters, which the
//! permanent remembers as for [`Rewrite::Choose`]
//! ([`Replacement::choose_by_opponent_as_enters`]).
//!
//! # `ChooseNamesWithOpponent`
//!
//! "You and an opponent each choose a card name" as it enters, each among the names of cards
//! `among` accepts. Its controller picks the opponent, who is no target, and then both choose,
//! the active player first ([CR 101.4]): "If multiple players would make choices and/or take
//! actions at the same time, the active player (the player whose turn it is) makes any choices
//! required". The second may choose the same name. The permanent remembers both names, and
//! [`crate::Named::Chosen`] reads both.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `EnterAsCopy`
//!
//! "You may have this enter as a copy of [an object the filter accepts] in [`zone`]", with
//! the face's exception at `except` ([`crate::Face::excepts`]) if it has one. `tapped` is
//! "enter tapped as a copy", only if it copies something. `when_you_do` names the face's
//! linked "When you do" ability ([`Replacement::enter_as_copy`] and its neighbours).
//!
//! # `EnterAsCopyWithCounter`
//!
//! "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
//! except it enters with a [`counter`] counter on it if [the permanent passes `if_copied`]"
//! ([`Replacement::enter_as_copy_with_counter`]).
//!
//! # `EnterAsCopyGaining`
//!
//! "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
//! except it has [the abilities of the exception at `except`] if that permanent doesn't have
//! [`unless`]" ([`Replacement::enter_as_copy_gaining`]).
//!
//! # `EntersAsForm`
//!
//! "As this enters, it becomes your choice of [forms]": its controller chooses one of these
//! exceptions of the face, each a power, a toughness and keywords
//! ([`Replacement::enters_as_form`]).
//!
//! # `EntersAsFlippedForm`
//!
//! "As this enters, flip a coin": it enters as the first of these exceptions of the face if the
//! coin comes up heads, and as the second if it comes up tails
//! ([`Replacement::enters_as_flipped_form`]).
//!
//! # `EntersAttachedToChosen`
//!
//! "As this enters, choose a [permanent the filter accepts] you control it could be attached
//! to. If you do, it enters attached to that permanent"
//! ([`Replacement::enters_attached_to_chosen`]).
//!
//! # `EnterAsCopyOf`
//!
//! They enter as copies of the permanent these name ([`Replacement::next_enter_as_copies_of`]),
//! the one the Aura with the ability enchants ([`Replacement::enter_as_copies_of_host`]), or the
//! one with the ability ([`Replacement::enter_as_copies_of_this`]).
//!
//! # `Madness`
//!
//! Madness's discard ([`Replaced::Discarded`]): the card is discarded but put into exile
//! rather than its owner's graveyard, and madness's triggered ability triggers
//! ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "that player
//! discards it, but exiles it instead of putting it into their graveyard".
//!
//! # `Sunburst`
//!
//! Sunburst ([CR 702.44a]): "Sunburst is a static ability that functions as an object is
//! entering the battlefield. “Sunburst” means “If this object is entering as a creature,
//! ignoring any type-changing effects that would affect it, it enters with a +1/+1 counter
//! on it for each color of mana spent to cast it. Otherwise, it enters with a charge
//! counter on it for each color of mana spent to cast it.”" Only the permanent a resolving
//! spell becomes counts any color ([CR 702.44b]): "Sunburst adds counters only if the
//! object with sunburst is entering the battlefield from the stack as a resolving spell".
//! Pentad Prism, Arcbound Wanderer, Engineered Explosives and Etched Oracle have it.
//!
//! [CR 702.44a]: https://yawgatog.com/resources/magic-rules/#R70244a
//! [CR 702.44b]: https://yawgatog.com/resources/magic-rules/#R70244b
//!
//! # `Compleated`
//!
//! Compleated ([CR 702.150a]): "it instead enters the battlefield with that many loyalty
//! counters minus two for each of those mana symbols": the Phyrexian symbols its player paid
//! life for as they cast it ([`crate::Ability::compleated`]).
//!
//! [CR 702.150a]: https://yawgatog.com/resources/magic-rules/#R702150a
//!
//! # `ChooseCard`
//!
//! "Choose [one of these cards]": its controller chooses one, which takes the place of the one
//! chosen before ([`Replaced::ThisAttaches`]). An ability of the same permanent copies "the last
//! chosen card" ([`crate::Modification::CopyEntryChoice`]). With none there, nothing is chosen,
//! and the one chosen before stays the last. Dinosaur Headdress.
//!
//! # `ChooseKeywords`
//!
//! "Choose that many distinct keywords as this enters": "As Rick enters, choose two
//! abilities from among first strike, vigilance, and lifelink."
//! ([`Replacement::choose_keywords_as_enters`], see [CR 614.12a]). Each of `among` is one
//! keyword, and `count`, one or two, is fewer than they are.
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
//!
//! # `EnterModified`
//!
//! "As [an object] enters, it becomes a 7/7 Dinosaur creature in addition to its other types":
//! the permanent has these changes as it enters and for as long as it stays on the battlefield
//! ([CR 614.1c], [`Replacement::enter_modified`]). It is never there without them, so what asks
//! about a creature entering sees one. A later copy of the permanent does not have them.
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c

#[cfg(doc)]
use super::super::{Replaced, Replacement};
#[cfg(doc)]
use super::Rewrite;
