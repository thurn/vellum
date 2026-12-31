//! The full rules of the variants of [`Governed`] about casting spells and
//! playing cards from a zone, and spending mana on them, one section for each variant. The
//! module holds no code: the variants' doc comments link here so that the enum stays short.
//!
//! # `SpendAnyTypeToActivate`
//!
//! "Mana of any type can be spent to activate [objects'] abilities.": as
//! [`Governed::SpendAsAnyColor`], for `{C}` symbols too (see CR 609.4b). Of the permanent
//! with the ability ([`Objects::This`]). Sharkey, Tyrant of the Shire.
//!
//! # `SpendAsAnyColorForAnything`
//!
//! Any mana as any color, for every cost.
//!
//! "You may spend mana as though it were mana of any color." Made with [`When::AsUsual`]
//! for "you", or for every player (Mycosynth Lattice). Like [`Governed::SpendAsAnyColorToCast`], but for every cost (see CR 609.4b).
//!
//! # `SpendOnlyAs`
//!
//! "You may spend white mana as though it were mana of any color. You may spend other mana only as
//! though it were colorless mana."
//!
//! "You may spend [color] mana as though it were mana of any color. You may spend other mana only
//! as though it were colorless mana.": of every cost its controller pays (see CR 609.4b). Mana of
//! the color pays any colored or hybrid symbol and no `{C}`, and any other mana pays `{C}` symbols
//! and generic mana. Made with [`When::AsUsual`]. Beside another rule that lets the player spend
//! mana as though it were mana of any color, this one still limits all other mana, since an effect
//! that says something can't be done takes precedence (see CR 101.2). Celestial Dawn.
//!
//! # `SpendColorAsColor`
//!
//! "You may spend white mana as though it were red mana."
//!
//! "You may spend [`from`] mana as though it were [`to`] mana.": for every cost its controller
//! pays, of spells, abilities and what a resolving effect asks for (see CR 609.4b). Mana of `from`
//! also pays each symbol that mana of `to` pays, the half of a hybrid symbol among them, and no
//! other. The mana stays what it is for whatever asks which colors were spent. Made with
//! [`When::AsUsual`]. Sunglasses of Urza.
//!
//! # `PlayMatchingLandsFrom`
//!
//! [`Governed::PlayLandsFrom`] for some lands.
//!
//! [`Governed::PlayLandsFrom`] for the lands that a filter accepts, as Crystal Skull, Isu
//! Spyglass's "you may play historic lands ... from the top of your library".
//!
//! # `PayLifeFromLibrary`
//!
//! Exile cards rather than pay life.
//!
//! "If you would pay life while your library has at least that many cards in it, exile that
//! many cards from the top of your library instead." (Ashiok, Wicked Manipulator). No life is
//! lost, and a player still can't pay more than they have (see CR 119.4).
//!
//! # `CastFromLibraryTop`
//!
//! Cast these from a library's top.
//!
//! "You may cast [filter] spells from the top of your library": the top card of the
//! library of each player it applies to may be cast if the filter accepts it, with its
//! normal timing and costs (see CR 601.3). The filter reads the spell's own
//! characteristics. Made with [`When::AsUsual`], as Augur of Autumn and Vizier of the
//! Menagerie (creature spells) and Mystic Forge (artifact and colorless nonland spells)
//! say it.
//!
//! Made with [`When::AsInstant`], "If you cast a spell this way, you may cast it as though it had
//! flash.": the flash is of a spell cast under this permission alone, so a spell that only another
//! permission accepts keeps its own timing. Never with `pay_life`. Elsha of the Infinite.
//!
//! With `pay_life`, "If you cast a spell this way, pay life equal to its mana value rather
//! than pay its mana cost.": an alternative cost ([CR 118.9]), which the permission asks
//! for, so the spell is cast from there for no other. X is 0 (see CR 107.3b). The cast is
//! offered only to a player with that much life ([CR 119.4]): "If a cost or effect allows
//! a player to pay an amount of life greater than 0, the player may do so only if their
//! life total is greater than or equal to the amount of the payment." Gwenom, Remorseless
//! says it.
//!
//! # `CastFromLibraryTopOnceEachTurn`
//!
//! One such cast each turn.
//!
//! "Once each turn, you may cast [a filter spell] from the top of your library": as
//! [`Governed::CastFromLibraryTop`], for the card's own costs, but each permanent that says it
//! lets its controller cast one such spell each turn, whoever's turn it is. Two of them give
//! two casts, and one that left and returned is a new object whose permission is unused.
//! Besides what the spell is, the filter may compare its power with a number, which is read
//! of the card in the library, a characteristic-defining ability included ([CR 604.3]):
//! "Characteristic-defining abilities function in all zones." Only a static ability says it.
//! Assemble the Players (creature spells with power 2 or less).
//!
//! # `PlotFromLibraryTop`
//!
//! "The top card of your library has plot. The plot cost is equal to its mana cost. You may
//! plot nonland cards from the top of your library." (see CR 702.170f). The card's own plot
//! ability works there too. Made with [`When::AsUsual`] for "you": Fblthp, Lost on the Range.
//!
//! # `CastFromGraveyard`
//!
//! Cast these from your graveyard.
//!
//! "You may cast [filter] spells from your graveyard": each player it applies to may cast the
//! cards in their graveyard whose face the filter accepts, with their normal timing and
//! costs, as often as they can pay ([CR 601.3]): "A player can begin to cast a spell only if
//! a rule or effect allows that player to cast it and no rule or effect prohibits that player
//! from casting it." Made with [`When::AsUsual`]. Hades, Sorcerer of Eld says it of every
//! spell during your turn.
//!
//! With `parts`, "by paying [parts] in addition to paying their other costs", an additional
//! cost ([CR 118.8]): "Some spells and abilities have additional costs." They are life or
//! forage, and a game's cards may name one that is paid with objects
//! ([`crate::AddedGrant`]). Life is checked ([CR 119.4]): "If a cost or effect allows a player to pay an amount of life greater than
//! 0, the player may do so only if their life total is greater than or equal to the amount of
//! the payment." With `enters_with`, "If you cast a spell this way, that [permanent] enters
//! with a [kind] counter on it." Noctis, Prince of Lucis has both, and Osteomancer Adept says it until end of turn. A player who may cast the
//! card from there in another way as well does so rather than pay `parts`.
//!
//! # `CastOnceFromGraveyard`
//!
//! One such cast, this turn.
//!
//! "You may cast [a filter spell] from your graveyard this turn.": as
//! [`Governed::CastFromGraveyard`], for the card's own costs and at its normal timing, but
//! for one spell ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect
//! allows that player to cast it". Only a resolving effect starts it, and each time it does
//! allows one cast, which uses it up as the spell becomes cast, whether or not the spell
//! resolves. A player who may cast the card from there in another way that costs no more does
//! that instead, and keeps this permission.
//!
//! With `enters_with`, "it enters with a [kind] counter on it", and with `changed`, "and is a
//! [subtype] in addition to its other types": what these say of the spell cast this way, and
//! of the permanent it becomes ([CR 400.7a]): "Effects from spells, activated abilities, and
//! triggered abilities that change the characteristics or controller of a permanent spell on
//! the stack continue to apply to the permanent that spell becomes." They only add card types
//! and subtypes. A copy of the spell has neither. Made with [`When::AsUsual`]. The Tomb of
//! Aclazotz.
//!
//! # `CastOnceFromGraveyardOf`
//!
//! "You may cast a creature spell from that player's graveyard this turn, and you may spend mana
//! as though it were mana of any color to cast that spell.": as `CastOnceFromGraveyard`, but from
//! the graveyard of `player`, found as the effect starts, whose seat the effect keeps in place of
//! an amount. It covers cards that reach that graveyard later. Each time an ability says it
//! allows one more cast. The mana of any color is for that spell alone: "this affects only how
//! the player may pay a cost" (see [CR 609.4b]). Only a resolving effect starts it. Made with
//! [`When::AsUsual`]. Whispersteel Dagger.
//!
//! # `CastFromAnyGraveyard`
//!
//! Cast matching spells from any graveyard ([CR 601.3]). With `exiled_instead`, exile a
//! spell cast this way instead of putting it into a graveyard. Made with [`When::AsUsual`].
//!
//! # `CastTopOfOwnGraveyardExiling`
//!
//! The same, for the top card of your graveyard only.
//!
//! "You may cast [filter] spells from the top of your graveyard. If a spell cast this way would
//! be put into a graveyard, exile it instead": only the card on top of the caster's own graveyard
//! (see CR 404.2), asked again each time they would begin a cast, so the card below is next once
//! it leaves. Where it lies matters only as the cast begins ([CR 601.3]). The spell has its
//! normal timing and costs, and one cast another way, as with flashback, isn't exiled. Made with
//! [`When::AsUsual`]. Bösium Strip.
//!
//! # `PlayExiledWithThis`
//!
//! "You may play cards exiled with this Class."
//!
//! "You may play cards exiled with this Class, and you may spend mana as though it were mana of
//! any color to cast those spells" ([CR 609.4b], so `{C}` still asks for its own mana).
//!
//! [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
//! [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
//!
//! # `CastFromZone`
//!
//! Matching spells can't be cast from these zones (see CR 601.3).
//!
//! # `PlayFromZone`
//!
//! No card in these zones can be played, as a land or a spell (Memory Vessel, CR 701.18b).
//!
//! # `EnterFromZone`
//!
//! Matching cards in these zones can't enter the battlefield (see CR 101.2).
//!
//! # `Enter`
//!
//! "Lands can't enter the battlefield": no matching object enters, from any zone or as a token, with
//! `When::Never`. What would enter is read as it would exist on the battlefield, so the face it
//! enters with, and what it enters as a copy of, decide. It stays where it is, a token is not
//! created, and a spell goes to its owner's graveyard, as an Aura spell with nothing to enchant does
//! (see [CR 303.4g]): "the Aura is put into its owner's graveyard instead of entering the battlefield." The
//! rest of an effect still happens (see [CR 101.3]): "Any part of an instruction that's impossible to
//! perform is ignored."
//!
//! [CR 101.3]: https://yawgatog.com/resources/magic-rules/#R1013
//! [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g
//!
//! # `PlayOpponentLibraryTop`
//!
//! Looking at and playing that top card: [`crate::phrases::PLAY_TOP_OF_THEIR_LIBRARY`] has its
//! rules.

// The names that the sections link to.
#[cfg(doc)]
use super::{Governed, When};
#[cfg(doc)]
use crate::effect::Objects;
