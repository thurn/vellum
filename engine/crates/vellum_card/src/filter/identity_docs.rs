//! The full rules of the variants of [`Filter`](super::Filter) about what an object is, whose it
//! is, its name, types and abilities, one section for each variant. The module holds no code: the
//! variants' doc comments link here so that the enum stays short.
//!
//! # `ColorNotedInDraft` {#noted-in-draft}
//!
//! One or more of the colors chosen as "you" drafted cards of the source's name (Regicide),
//! which the game's setup notes for each player. A game with no draft notes none, so no object
//! passes: a Regicide then has no legal target and can't be cast. A colorless object passes in
//! no game.
//!
//! # `CreatureTypeNotedInDraft` {#noted-type}
//!
//! Has a creature type that "you" noted as they drafted (Paliano Vanguard), which the game's
//! setup says for each player. It reads the types an object has now, after the effects of layer
//! 4 (see CR 613.1d), so a creature with every creature type passes once any type is noted. An
//! object with two noted types passes once.
//!
//! # `Whose`
//!
//! Controlled by (on the battlefield or stack) or owned by (elsewhere) one of these players,
//! read for the controller of the spell or ability the filter is part of: "you control", "an
//! opponent controls", "your graveyard" ([CR
//! 109.4](https://yawgatog.com/resources/magic-rules/#R1094)): "Only objects on the stack or on
//! the battlefield have a controller." Held by reference, as a [`Players`] names filters.
//!
//! The players are the card's words, not what they come to in a two-player game. "You don't
//! control" is `Filter::Not(&Filter::Whose(&Players::You))`, which a teammate's object passes
//! and [`Players::EachOpponent`] does not ([CR
//! 102.3](https://yawgatog.com/resources/magic-rules/#R1023)): "a player's teammates are the
//! other players on their team, and the player's opponents are all players not on their team."
//!
//! # `OwnedByController`
//!
//! Owned by the player who controls it: "a spell they don't own" is
//! `Filter::Not(&Filter::OwnedByController)` of a spell a player casts, whoever controls the
//! ability that asks. The two differ as [CR 108.3] says: "The owner of a card in the game is
//! the player who started the game with it in their deck." A copy of a spell is owned by
//! "the player under whose control it was put on the stack" ([CR 112.2]). An object with no
//! owner, as in a zone players share, counts as owned, and so does a card in a zone where
//! it has no controller. Gonti, Night Minister.
//!
//! # `Commander`
//!
//! Is a commander ([CR 903.3]): "This designation is not a characteristic of the object
//! represented by the card; rather, it is an attribute of the card itself." A copy of a
//! commander is not one. Not a commander is "noncommander".
//!
//! What it names depends on the zone it is read in ([CR 903.3d]): "If an effect refers to
//! controlling a commander, it refers to a permanent on the battlefield that is a commander. If
//! an effect refers to casting a commander, it refers to a spell that is a commander. If an
//! effect refers to a commander in a specific zone, it refers to a card in that zone that is a
//! commander." So Bastion Protector's "commander creatures you control" is this with
//! [`Filter::Whose`] over the battlefield, and Command Beacon's "your commander ... from the
//! command zone" is this with [`Filter::Owned`] over that zone
//! ([`crate::your_commander_in_command_zone`]). In a game without commanders it passes nothing.
//!
//! # `SameNameAs`
//!
//! Has a name in common with one of these objects, as Surgical Extraction's "cards with the
//! same name as that card" and Maelstrom Pulse's "all other permanents with the same name
//! as that permanent" ([CR 201.2a]): "Two or more objects have the same name if they have
//! at least one name in common". Names are copiable values, which no text-changing effect
//! touches, and a split card off the stack has both. An object with no name shares none. Only a
//! resolution reads it ([`Filter::compares_names`]), or the matcher of a
//! cast ([`Filter::compares_with_cards`]) or an entry ([`Filter::is_named_as_exiled`]), or, with
//! [`crate::Objects::This`], the matcher of one object a trigger is about
//! ([`Filter::compares_own_name`]).
//!
//! # `SharesNameWithAnother`
//!
//! Some other permanent that the inner filter accepts has a name in common with it. Under
//! [`Filter::Not`] it is Yenna, Redtooth Regent's "that doesn't have the same name as another
//! permanent you control" and The Apprentice's Folly's "that doesn't have the same name as a
//! token you control". Unlike [`Filter::SameNameAs`] it names no object of a resolution, so a
//! target's filter may ask it, as the target is chosen and again as the spell or ability
//! resolves ([CR 608.2b]). "Two or more objects have the same name if they have at least one
//! name in common" ([CR 201.2a]), so either name of a Room with both doors unlocked counts, and
//! "an object with no name doesn't have the same name as any other object", so a face-down
//! permanent never passes. The layers read no names, so a static ability can't have it.
//!
//! # `AttachedTo`
//!
//! Is attached to one of these objects ([CR 701.3a]): "To attach an Aura, Equipment, or
//! Fortification to an object or player means to take it from where it currently is and put
//! it onto that object or player." With [`crate::Objects::AttachedTo`], With Great Power's
//! "each Aura and Equipment attached to it" counts what is attached to the enchanted
//! creature, itself among them. A static ability's amount reads it as its layer applies,
//! and the instructions of a resolving spell or ability as they read [`Filter::OneOf`]
//! ([`Filter::compares_names`]). [`crate::Objects::All`] is any one host: "to a creature".
//! A target reads only every permanent: Aura Graft's "Aura that's attached to a permanent".
//!
//! # `ManaCostIs`
//!
//! Its printed mana cost is exactly one of these, as Urza's Saga's "artifact card with
//! mana cost {0} or {1}" says ([CR 202.1a]): "The mana cost of an object represents what
//! a player must spend from their mana pool to cast that card." This is no test of mana
//! value: a card whose cost is {U} or {X} is not one of {0} and {1}, and a card with no
//! mana cost has none to compare ([CR 202.1b]): "Some objects have no mana cost." The
//! cost is the object's copiable one, so a copy has the cost of what it copies.
//!
//! # `Chosen`
//!
//! Has the value of `kind` chosen as the permanent the filter is printed on entered
//! ([`crate::Replacement::choose_as_enters`]), or chosen earlier in the same resolution
//! ([`crate::Effect::ChooseValue`]) ([CR 607.2d]): "If an object has an ability printed on
//! it that causes a player to 'choose a [value]' and an ability printed on it that refers to
//! 'the chosen [value],' ... those abilities are linked." With no value chosen, nothing
//! passes. By kind:
//!
//! - [`ChosenKind::Color`]: its colors include the chosen color, as Heraldic Banner's
//!   "Creatures you control of the chosen color".
//! - [`ChosenKind::CreatureType`]: it has the chosen creature type, as Metallic Mimic's
//!   "creature you control of the chosen type" and Cavern of Souls' "creature spell of the
//!   chosen type"; a changeling has every one.
//! - [`ChosenKind::PlaneswalkerType`]: it has the chosen planeswalker type.
//! - [`ChosenKind::BasicLandType`]: it has the chosen basic land type.
//! - [`ChosenKind::CardType`]: it has the chosen card type, as Fertile Imagination's "each
//!   card of the chosen type".
//! - [`ChosenKind::CardName`]: it has the chosen name, as Cabal Therapy's "discards all
//!   cards with that name" and Disruptor Flute's "Spells with the chosen name" ([CR 201.2a]):
//!   "Two or more objects have the same name if they have at least one name in common". A
//!   name is a copiable value, so a split card has both of its halves' names, and "another
//!   card" is no card's name. A resolution, a spell's cost ([`Filter::compares_names`]) and a
//!   static ability of the permanent that chose it read it.
//!
//! A chosen player is no characteristic: "the chosen player's" is
//! `Filter::Whose(&Players::Chosen)`, and `check` refuses this of a player or a word. A source
//! remembers one chosen value, so a filter reads at most one ([`Filter::reads_chosen`]).
//!
//! # `ChosenNumberIs`
//!
//! An object with any of the listed characteristics (mana value, power, or toughness) equal
//! to the chosen number ([CR 607.2d], [CR 202.3e], [CR 208.3]). A creature, or a noncreature
//! object off the battlefield with printed power and toughness (such as a Vehicle spell), has
//! power and toughness; other objects have only mana value.
//!
//! # `SharesCreatureTypeWithThis`
//!
//! Shares a creature type with the object the filter is printed on ([CR 702.38a]): amplify's
//! "cards from your hand that share a creature type with it", Aven Warhawk's and Kilnmouth
//! Dragon's, and the same test Coat of Arms and Kindred Discovery make. A changeling is
//! every creature type (see CR 702.73a), so it shares one with any object that has one. The
//! reader passes the slot of the filter's source plus one as X, as [`Filter::Targets`]'s
//! does; with X 0 there is no source and nothing passes.
//!
//! # `HasAdventure`
//!
//! "Has an Adventure" ([CR 716.2a]): "If an effect refers to a card, spell, or permanent that
//! “has an Adventure,” it refers to an object that has the alternative characteristics of an
//! Adventure spell, even if the object currently doesn’t use them." A copy and a token that is a
//! copy of one pass. A spell cast as an Adventure does not, since it "has only its alternative
//! characteristics" ([CR 716.3b]), and the cards' rulings say so of it. Nor does a face-down
//! object, a split card or an omen card. Edgewall Inn's "target card that has an Adventure
//! from your graveyard".
//!
//! # `NoAbilities`
//!
//! Has no abilities: "a creature card with no abilities". A permanent is read after the
//! layers, so one that lost its abilities has none and one that was given flying has one. A
//! quality an effect states is no ability ([CR 113.12]): "A Runeclaw Bear enchanted by an
//! Aura that says “Enchanted creature is red” or “Enchanted creature can’t be blocked” would
//! get +2/+2." A card elsewhere also has the ways its text gives to cast it, such as kicker,
//! and what an effect gives it there. Fang-Druid Summoner and Rise from the Wreck.
//!
//! # `HasActivatedAbility`
//!
//! Has an activated ability, mana abilities among them: The Enigma Jewel's "nonlands with
//! activated abilities" ([CR 602.1]): "Activated abilities have a cost and an effect. They
//! are written as “[Cost]: [Effect.] [Activation instructions (if any).]”" Keywords that are
//! activated abilities, such as equip, cycling and crew, count, and so does a basic land
//! type's mana ability. Suspend, plot and foretell are special actions and don't count. A
//! permanent is read with what effects gave it and took from it. The layers don't read it,
//! so a static ability can't have it.
//!
//! # `HasManaAbility`
//!
//! Has a mana ability: "an artifact card with a mana ability". An activated mana ability counts
//! ([CR 605.1a]), a basic land type's among them, and so does a triggered one ([CR 605.1b]),
//! such as Mana Flare's. An effect that replaces the mana a permanent produces, as Mana
//! Reflection's does, is no mana ability. A permanent is read with what effects gave it and
//! took from it. The layers don't read it, so a static ability can't have it. Moonsilver Key.
//!
//! # `Historic`
//!
//! "Historic" ([CR 700.6]): "The term historic refers to an object that has the legendary
//! supertype, the artifact card type, or the Saga subtype." It is read of a permanent, a spell
//! or a card in any zone, as [`Filter::Types`] and [`Filter::Supertypes`] are, and an object
//! with several of the three is no more historic than one with one ([`Filter::is_historic`]).
//! Jhoira, Weatherlight Captain's "whenever you cast a historic spell", Samwise Gamgee's
//! "target historic card from your graveyard" and Sanctum Spirit's "discard a historic card".
//!
//! # `SharesCardTypeWith`
//!
//! Has a card type in common with one of these objects, which the resolution names
//! ([CR 205.2b]): "Some objects have more than one card type ... Such objects satisfy the
//! criteria for any effect that applies to any of their card types." Supertypes and subtypes
//! don't count. Baral and Kari Zev's "a spell ... that shares a card type with it", of
//! [`crate::Objects::TriggeredOn`], in the [`crate::CastTerms::spell`] of a cast offered as
//! the ability resolves. A spell that has left the stack is read as it last was, and so are a
//! target the resolution moved, also as [`crate::Objects::Each`], and what it sacrificed
//! ([`crate::Objects::Sacrificed`]), as Chaotic Transformation needs. Conditions, instructions
//! ([`Filter::compares_names`]) and permissions to cast from a library pass those types as X.
//!
//! # `ControllerHasAtMost`
//!
//! Controlled by a player who controls that many or fewer matching permanents: Sheltering Prayers'
//! "basic lands each player controls have shroud as long as that player controls three or fewer
//! lands", of lands and at most 3. Each player's permanents are counted apart, so one player's
//! lands can pass while another's don't. The permanent itself is counted if it matches. The
//! layers read it, by what the layers before have settled. An object off the battlefield never
//! passes.
//!
//! # `CreatedWithThis`
//!
//! A token created with this permanent: Dual Nature's "exile all tokens created with this
//! enchantment" ([CR 607.2]). It is a token that an ability of the object with this one created,
//! whoever controls it now, even once that object has left the battlefield. A second permanent with
//! the same name finds only its own tokens, and so does the same card once it has returned, which is
//! a new object (see CR 400.7). A copy of such a token that something else creates is not one. Only
//! the instructions of a resolving ability read it ([`Filter::compares_names`]).
//!
//! [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
//! [CR 112.2]: https://yawgatog.com/resources/magic-rules/#R1122
//! [CR 113.12]: https://yawgatog.com/resources/magic-rules/#R11312
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
//! [CR 202.1a]: https://yawgatog.com/resources/magic-rules/#R2021a
//! [CR 202.1b]: https://yawgatog.com/resources/magic-rules/#R2021b
//! [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
//! [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
//! [CR 208.3]: https://yawgatog.com/resources/magic-rules/#R2083
//! [CR 602.1]: https://yawgatog.com/resources/magic-rules/#R6021
//! [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
//! [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
//! [CR 607.2]: https://yawgatog.com/resources/magic-rules/#R6072
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 700.6]: https://yawgatog.com/resources/magic-rules/#R7006
//! [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
//! [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
//! [CR 716.2a]: https://yawgatog.com/resources/magic-rules/#R7162a
//! [CR 716.3b]: https://yawgatog.com/resources/magic-rules/#R7163b
//! [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
//! [CR 903.3d]: https://yawgatog.com/resources/magic-rules/#R9033d
//!
//! # `ExiledWithCardsNamed` {#exiled-with-cards-named}
//!
//! "A card you exiled with cards named Arcane Savant": the cards that the player who is "you"
//! exiled as the ability of any card of theirs with that name let them
//! ([`crate::Drafting::ExileBeforeShuffle`]). The two abilities are linked ([CR 607.2]). No
//! permanent existed then, so the link names the player and the name, and every object with the
//! second ability finds all of those cards. One that has left exile is a new object, and is no
//! longer among them (see CR 400.7).
//!
//! # `TargetedByAbilityOf`
//!
//! "That isn't the target of an ability from another creature named Goblin Artisans": on the stack
//! there is an activated or triggered ability that targets the object and whose source the inner
//! filter accepts. The source is read as it is now, or as it last existed if it has left its zone
//! ([CR 608.2h], see CR 113.7a). An ability is not a spell, so a spell that targets the object
//! doesn't count. It is read as the target is chosen and again as the ability resolves
//! (see CR 608.2b).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//!
//! # `LastCardDrawnThisTurn`
//!
//! "The last card you drew this turn" (Jandor's Ring): the card in a player's hand that they drew
//! after every other card they drew this turn. A card that left the hand is a new object (see CR
//! 400.7), so once the last card drawn is gone no card in the hand is the last one drawn, even if
//! that card came back. A card put into a hand without being drawn is not one (see [CR 121.1]):
//! "A player draws a card by putting the top card of their library into their hand."
//!
//! [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211

// The names that the sections link to.
#[cfg(doc)]
use super::Filter;
#[cfg(doc)]
use crate::ChosenKind;
#[cfg(doc)]
use crate::effect::Players;
