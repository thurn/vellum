//! The full rules of the variants of [`Governed`] about playing lands and casting
//! from the top of a library, one section for each variant. The module holds no code: the variants' doc comments link here so that the
//! enum stays short.
//!
//! # `ExtraLandPlays`
//!
//! "You may play [n] additional lands."
//!
//! "You may play [n] additional lands on each of your turns": more land plays each turn for the
//! players it applies to ([CR 305.2]): "A player can normally play one land during their turn;
//! however, continuous effects may increase this number." Each permanent that makes one adds its
//! `n`, so two that each add one let a player play three lands. Made with [`When::AsUsual`] for
//! "you", as Exploration, Azusa, Lost but Seeking and Oracle of Mul Daya say it.
//!
//! # `PlayLands`
//!
//! "You can't play lands", with [`When::Never`].
//!
//! "You can't play lands": the players it applies to can't play a land from any zone, whatever
//! lets them play one or adds to their land plays (see CR 101.2). Made with [`When::Never`], as
//! Aggressive Mining says it. An effect may still put a land onto the battlefield, since that is
//! not playing it (see CR 305.4).
//!
//! # `PlayLandsNamed`
//!
//! "Until your next turn, ... lands with the chosen name can't be played.": the players it applies
//! to can't play a land with that name from any zone (see CR 101.2). Made with [`When::Never`] by a
//! resolving effect, of the name chosen earlier in the same resolution ([`Named::SpellChosen`]),
//! which the effect keeps. A card with two land faces may still be played with the face that has
//! another name. An effect may still put such a land onto the battlefield, since that is not
//! playing it (see CR 305.4). Conjurer's Ban says it beside [`Governed::CastNamed`]. A static
//! ability says it of the names of permanents ([`Named::NonbasicOfPermanent`]), as Cornered Market
//! does.
//!
//! # `PlayMatchingLands`
//!
//! "Players can't ... play lands with a name originally printed in the Arabian Nights expansion":
//! the players it applies to can't play a land that the filter accepts from any zone (see CR
//! 101.2). Made with [`When::Never`] by a static ability. A card with two land faces may still be
//! played with a face that the filter doesn't accept, and an effect may still put such a land onto
//! the battlefield, since that is not playing it (see CR 305.4). City in a Bottle says it beside
//! [`Governed::CastSpells`].
//!
//! # `PlayLandsFrom`
//!
//! "You may play lands from your graveyard": lets the players it applies to play land cards from
//! the named zone using their normal land plays and timing ([CR 116.2a]): "To play a land, a
//! player puts that land onto the battlefield from the zone it was in (usually that player's
//! hand)." Made with [`When::AsUsual`] for [`Zone::Graveyard`], as Crucible of Worlds, Ramunap
//! Excavator, and Icetill Explorer say it, or for [`Zone::Library`], which means the top card of
//! the library: "You may play lands from the top of your library", as Augur of Autumn and Courser
//! of Kruphix say it.
//!
//! # `PlayOtherGraveyardsAsYours`
//!
//! "You may play lands and cast spells from other players' graveyards as though those cards were in
//! your graveyard."
//!
//! "You may play lands and cast spells from other players' graveyards this turn as though those
//! cards were in your graveyard" ([CR 609.4]): "Some effects state that a player may do something
//! “as though” some condition were true or a creature can do something “as though” some condition
//! were true. This applies only to the stated action." So it lets no card be played by itself: a card
//! there may be played where something lets its player play it from their own graveyard, such as its
//! flashback, or "you may play lands from your graveyard". An effect that gives an ability to "cards in
//! your graveyard", such as escape, does not give it to a card there, which is in another graveyard. It gives no use of the abilities those cards
//! have in a graveyard, and no payment takes a card of another player's graveyard. Made with
//! [`When::AsUsual`] for "you". The ban that Shaman's Trance says beside it, "other players can't play
//! lands or cast spells from their graveyards", is [`Governed::PlayFromZone`](super::Governed) of the
//! graveyard for each opponent.
//!
//! # `CastFromLibraryTopWithParts`
//!
//! "You may cast [filter] spells from the top of your library by [paying `parts`] in addition to
//! paying their other costs": as [`Governed::CastFromLibraryTop`], for the card's own costs and
//! an additional one ([CR 118.8]): "Some spells and abilities have additional costs." The cost
//! joins the spell's total cost ([CR 601.2f]), so it combines with the spell's own additional and
//! alternative costs, and the spell is offered only while it can be paid. Another permission that
//! asks for nothing more is a way of its own to cast the card. Nothing in the filter may turn on
//! the value of X. Falco Spara, Pactweaver.
//!
//! [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//!
//! # `CastFromLibraryTopWithHaste`
//!
//! "You may cast [filter] spells from the top of your library. If you cast a creature spell this way,
//! it gains haste until end of turn.": as [`Governed::CastFromLibraryTop`], for the card's own costs.
//! Haste is given to the spell as it is put onto the stack, and the permanent it becomes keeps it
//! ([CR 400.7a]): "Effects from spells, activated abilities, and triggered abilities that change the
//! characteristics or controller of a permanent spell on the stack continue to apply to the permanent
//! that spell becomes." It stays when the permanent that gave the permission has left. A player with
//! another such permission for the card uses this one. Made with [`When::AsUsual`]. Thundermane Dragon.
//!
//! [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
//! [`Governed::CastFromLibraryTop`]: super::Governed::CastFromLibraryTop
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//!
//! [`When::AsUsual`]: super::When::AsUsual
//! [`When::Never`]: super::When::Never
//! [`Zone::Graveyard`]: crate::Zone::Graveyard
//! [`Zone::Library`]: crate::Zone::Library
//! [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
//! [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
//!
//! # `LandDuringCascade`
//!
//! "As you cascade, you may put a land card from among the exiled cards onto the battlefield
//! tapped." ().
//!
//! As one of the players this is for cascades, they may put a land card from among the cards that
//! ability exiled onto the battlefield tapped under their control: after the last card is exiled and
//! before they decide whether to cast the nonland card, also when cascade found no such card. Only
//! cascade ([CR 702.85a]) does this, not another instruction that exiles cards until one is found.
//! It is no land play (see CR 305.4). Each ability that says so allows one land. The cards left go
//! to the bottom of the library with the rest. Averna, the Chaos Bloom.
//!
//! [CR 702.85a]: https://yawgatog.com/resources/magic-rules/#R70285a

#[cfg(doc)]
use super::Governed;
