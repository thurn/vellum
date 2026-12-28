//! The full rules of the variants of [`Governed`](super::Governed) about playing lands, one section
//! for each variant. The module holds no code: the variants' doc comments link here so that the
//! enum stays short.
//!
//! # `ExtraLandPlays`
//!
//! "You may play [n] additional lands on each of your turns": more land plays each turn for the
//! players it applies to ([CR 305.2]): "A player can normally play one land during their turn;
//! however, continuous effects may increase this number." Each permanent that makes one adds its
//! `n`, so two that each add one let a player play three lands. Made with [`When::AsUsual`] for
//! "you", as Exploration, Azusa, Lost but Seeking and Oracle of Mul Daya say it.
//!
//! # `PlayLands`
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
//! playing it (see CR 305.4). Conjurer's Ban says it beside [`Governed::CastNamed`].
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
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//!
//! [`When::AsUsual`]: super::When::AsUsual
//! [`When::Never`]: super::When::Never
//! [`Zone::Graveyard`]: crate::Zone::Graveyard
//! [`Zone::Library`]: crate::Zone::Library
//! [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
//! [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
