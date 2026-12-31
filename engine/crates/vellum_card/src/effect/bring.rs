//! What [`Effect::Bring`](super::Effect::Bring) holds: the instructions that bring objects or
//! tokens from one place to another in steps of their own.

use super::operands::Operands;
use super::{Amount, Arrival, Effect, Objects, Players, PutOnto, SizedTokens};
use crate::characteristics::Types;
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::filter::Filter;

/// A multi-step instruction that moves cards or makes tokens.
#[derive(Clone, Copy, Debug)]
pub enum Bring {
    /// "Search your library, graveyard, and/or outside the game for [a card `filter` accepts]
    /// you own, reveal it, and put it into your hand. If you search your library this way,
    /// shuffle." A card outside the game is in the sideboard
    /// ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)). Invasion of Arcavios.
    SearchZonesOrOutside { filter: Filter },
    /// "You may reveal [a card `filter` accepts] you own from outside the game or choose a
    /// face-up [such] card you own in exile. Put that card into your hand." Outside the game is
    /// the sideboard ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)). Karn,
    /// the Great Creator.
    WishOrExile { filter: Filter },
    /// "You may reveal exactly two cards you own with different names from outside the game. An
    /// opponent chooses one of them. You put that card into your hand." Outside the game is the
    /// sideboard ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)), and the card
    /// that is not chosen stays there. Extrapolate the Impossible.
    WishTwoDifferentOpponentChooses,
    /// "Search your library and/or outside the game for exactly `count` [cards `filter` accepts]
    /// you own with different names, then reveal those cards. An opponent chooses `keep` of them.
    /// Put the chosen cards into your hand and shuffle the rest into your library." Outside the
    /// game is the sideboard ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)).
    /// The searcher finds the whole set or nothing, and a library searched is shuffled either
    /// way. Turtles Forever.
    SearchOutsideSplit { filter: Filter, count: u8, keep: u8 },
    /// "Exile cards from the top of your library until you exile `matches` [cards `filter`
    /// accepts]. You may cast one of them without paying its mana cost. Put one of them into
    /// your hand. Then put the other cards exiled this way on the bottom of your library in a
    /// random order." `cast` offers the cast and names the matching cards as
    /// [`Objects::Those`](super::Objects::Those). Invasion of Alara.
    ExileUntilCastOne {
        player: Players,
        filter: Filter,
        matches: u8,
        cast: &'static Effect,
    },
    /// "Exile cards from the top of your library until you exile a [card `hit` accepts], then
    /// put that card into your hand. If the card's mana value is `repeat_at` or greater, repeat
    /// this process." The other cards stay exiled. The outcome is the cards put into hand, so
    /// the next instruction's [`Amount::ThatMany`](super::Amount::ThatMany) is how many
    /// there are. Demonlord Belzenlok.
    ExileUntilToHand {
        player: Players,
        hit: Filter,
        repeat_at: u8,
    },
    /// [`Effect::CreateSizedTokens`] whose tokens arrive as `arrival` says: "create a tapped and
    /// attacking X/X green Dinosaur creature token". Ghalta and Mavren.
    SizedTokensArriving(&'static SizedTokens, &'static Arrival),
    /// "Exile [objects] until [anchor] leaves the battlefield", for an anchor other than the
    /// ability's source ([`super::build::exile_until_leaves`]).
    ExileUntilLeaves { objects: Objects, anchor: Objects },
    /// "You may play a card you own from outside the game this turn." The card is chosen as it is
    /// played, at the time and for the costs it could be played with from a hand, and stays outside
    /// the game until then ([CR 400.11b]): "Some effects bring cards into a game from outside the
    /// game." A land uses one of the player's land plays (see CR 305.2). Wish.
    ///
    /// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
    PlayFromOutsideThisTurn,
    /// "For each of these attackers, create a token that's a copy of it and that's blocking it"
    /// ([`super::build::create_copies_blocking`]).
    CopiesBlocking(Players, Objects),
    /// "Cast any number of [spells `filter` accepts] from among cards you own outside the game
    /// without paying their mana costs", one after another as the ability resolves ([CR 608.2g]):
    /// "If an effect specifically instructs or allows a player to cast a spell during resolution,
    /// they do so by following the steps in rules 601.2a-i, except no player receives priority after
    /// it's cast." A card outside the game is in the sideboard (see CR 400.11b), never in exile.
    /// Each cast is asked of the spell the card would be, so an adventurer card passes for the face
    /// that `filter` accepts alone. The outcome is the spells cast. Spawnsire of Ulamog.
    ///
    /// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
    CastAnyNumberFromOutsideFree { filter: &'static Filter },
    /// "Exchange your hand and library": the cards of each become the cards of the other, though one
    /// of them holds none ([CR 701.12f]). No card is drawn, and the shuffle is an instruction of its
    /// own. Mordenkainen.
    ///
    /// [CR 701.12f]: https://yawgatog.com/resources/magic-rules/#R70112f
    ExchangeHandAndLibrary(Players),
    /// `put` ([`Effect::PutOntoBattlefield`]), whose counters of each kind in `only` are given only
    /// to a permanent that is one of those types as it enters: "Each of them enters with an
    /// additional +1/+1 counter on it if it's a creature and an additional loyalty counter on it if
    /// it's a planeswalker." Each kind is asked about as [`PutOnto::counters_if`] says. Semester's
    /// End.
    ReturnCountedByType {
        put: &'static PutOnto,
        only: &'static [(CounterKind, Types)],
    },
    /// [`Bring::ReturnCountedByType`] whose conditions are filters: "It enters with X additional
    /// +1/+1 counters on it if it's a creature and X additional charge counters on it if it's a
    /// Spacecraft". A filter is one card type or several ([`Filter::Types`]), one subtype
    /// ([`Filter::Subtype`]) or "its mana cost contains {X}" ([`Filter::ManaCostHasX`], The
    /// First Tyrannic War), read of the permanent as it would exist on the battlefield
    /// ([CR 614.12]). A permanent that is both gets both. Chief Montgomery Scott.
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    ReturnCountedByFilter {
        put: &'static PutOnto,
        only: &'static [(CounterKind, &'static Filter)],
    },
    /// "Create one token with base power and toughness independently read from the specified
    /// card": "create a black Zombie creature token with power equal to that card's power and
    /// toughness equal to that card's toughness". The two numbers are read once, from the card as
    /// it last was where an instruction before moved it from, and are copiable values of the token
    /// ([CR 111.3]): "The characteristic values defined this way are functionally equivalent to the
    /// characteristic values that are printed on a card; for example, they define the token's
    /// copiable values." Soul Separator.
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    TokenWithStats {
        token: &'static CardDef,
        from: Objects,
    },
    /// `put` ([`Effect::PutOntoBattlefield`]), whose creatures enter blocking `attacker`: "put a
    /// creature card from your hand onto the battlefield blocking that creature" ([CR 509.4]).
    /// They were never declared as blockers, so nothing that triggers on a creature blocking does,
    /// and nothing asks whether they could block it. They enter all the same, blocking nothing, once
    /// that creature is no longer attacking. Aetherplasm.
    ///
    /// [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
    PutBlocking {
        put: &'static PutOnto,
        attacker: Objects,
    },
    /// "Create an X/X creature token of the chosen color and type, where X is [size]": as
    /// [`super::Effect::CreateSizedTokens`], of a token whose color and creature type are those the
    /// ability's source chose as it entered ([`crate::ChosenKind::ColorAndCreatureType`]). Both are
    /// copiable values of the token ([CR 111.3]), and its name follows from the type (see
    /// CR 111.4). A source that has left the battlefield still says what it chose, and one that
    /// chose nothing gives the token no color and no creature type. Riptide Replicator.
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    SizedTokensOfChosen(&'static SizedTokens),
    /// "Create [a token] that's attacking. Its power is equal to [power] and its toughness is
    /// equal to [toughness]": the ability's controller creates one, arriving as `arrival` says.
    /// Both amounts are read once, as the instruction applies, and are copiable values of the
    /// token ([CR 111.3]). Gemini Engine.
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    TokenWithSizeArriving {
        token: &'static CardDef,
        power: &'static Amount,
        toughness: &'static Amount,
        arrival: &'static Arrival,
    },
    /// "Return [objects] to the command zone" ([`super::build::return_to_command_zone`]). An object
    /// that has left the zone it was in when the effect named it stays where it is. Hellkite
    /// Courser.
    IntoCommandZone(Objects),
    /// "Exile target creature and all Auras attached to it. Note the number and kind of counters that
    /// were on that creature": as [`Effect::Exile`], and each card exiled keeps the counters that were
    /// on it as a permanent, for [`Bring::ReturnNoted`], for as long as it stays in exile. A token
    /// keeps nothing. The outcome is the objects exiled. Tawnos's Coffin.
    ExileNoting(Objects),
    /// `put` ([`Effect::PutOntoBattlefield`]), of cards that [`Bring::ExileNoting`] exiled: "return
    /// that exiled card to the battlefield under its owner's control tapped with the noted number and
    /// kind of counters on it." They are on it as it enters ([CR 122.6]), beside those of `put`.
    /// Tawnos's Coffin.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    ReturnNoted(&'static PutOnto),
    /// "Open `count` Attractions" ([`super::build::open_attractions`]).
    OpenAttractions { player: Players, count: u8 },
}

impl Bring {
    /// Whether what it does to every object it names is one event, and not the steps of a search,
    /// a reveal or a later play (see CR 608.2f).
    pub const fn acts_at_once(&self) -> bool {
        matches!(
            self,
            Bring::SizedTokensArriving(..)
                | Bring::SizedTokensOfChosen(_)
                | Bring::TokenWithSizeArriving { .. }
                | Bring::ExileUntilLeaves { .. }
                | Bring::ReturnCountedByType { .. }
                | Bring::ReturnCountedByFilter { .. }
                | Bring::PutBlocking { .. }
                | Bring::CopiesBlocking(..)
                | Bring::IntoCommandZone(_)
                | Bring::ExileNoting(_)
                | Bring::ReturnNoted(_)
        )
    }

    /// Whether it creates tokens.
    pub(crate) const fn creates_tokens(&self) -> bool {
        matches!(
            self,
            Bring::SizedTokensArriving(..)
                | Bring::SizedTokensOfChosen(_)
                | Bring::TokenWithStats { .. }
                | Bring::TokenWithSizeArriving { .. }
                | Bring::CopiesBlocking(..)
        )
    }

    /// The objects it moves to another zone, where it names them.
    pub(crate) const fn moves(&self) -> Option<&Objects> {
        match self {
            Bring::ExileUntilLeaves { objects, .. }
            | Bring::ExileNoting(objects)
            | Bring::IntoCommandZone(objects) => Some(objects),
            Bring::ReturnCountedByType { put, .. }
            | Bring::ReturnCountedByFilter { put, .. }
            | Bring::ReturnNoted(put)
            | Bring::PutBlocking { put, .. } => Some(&put.objects),
            Bring::SearchZonesOrOutside { .. }
            | Bring::WishOrExile { .. }
            | Bring::WishTwoDifferentOpponentChooses
            | Bring::SearchOutsideSplit { .. }
            | Bring::ExileUntilCastOne { .. }
            | Bring::ExileUntilToHand { .. }
            | Bring::SizedTokensArriving(..)
            | Bring::SizedTokensOfChosen(_)
            | Bring::PlayFromOutsideThisTurn
            | Bring::CastAnyNumberFromOutsideFree { .. }
            | Bring::ExchangeHandAndLibrary(_)
            | Bring::OpenAttractions { .. }
            | Bring::TokenWithStats { .. }
            | Bring::TokenWithSizeArriving { .. }
            | Bring::CopiesBlocking(..) => None,
        }
    }

    /// The players, objects, amounts and filter the instruction reads.
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            Bring::SearchZonesOrOutside { filter }
            | Bring::WishOrExile { filter }
            | Bring::SearchOutsideSplit { filter, .. } => {
                Operands::of_players(&Players::You).filter(Some(filter))
            }
            Bring::ExileUntilCastOne { player, filter, .. } => {
                Operands::of_players(player).filter(Some(filter))
            }
            Bring::ExileUntilToHand { player, hit, .. } => {
                Operands::of_players(player).filter(Some(hit))
            }
            Bring::CastAnyNumberFromOutsideFree { filter } => {
                Operands::of_players(&Players::You).filter(Some(filter))
            }
            Bring::PlayFromOutsideThisTurn | Bring::WishTwoDifferentOpponentChooses => {
                Operands::of_players(&Players::You)
            }
            Bring::ExchangeHandAndLibrary(player) | Bring::OpenAttractions { player, .. } => {
                Operands::of_players(player)
            }
            Bring::SizedTokensArriving(sized, _) | Bring::SizedTokensOfChosen(sized) => Operands {
                size: Some(&sized.size),
                ..Operands::of_players(&sized.player).amount(&sized.count)
            },
            Bring::ReturnCountedByType { put, .. }
            | Bring::ReturnCountedByFilter { put, .. }
            | Bring::ReturnNoted(put) => Operands {
                others: put.under.as_ref(),
                ..Operands::of_objects(&put.objects)
            },
            Bring::PutBlocking { put, attacker } => Operands {
                others: put.under.as_ref(),
                to: Some(attacker),
                ..Operands::of_objects(&put.objects)
            },
            Bring::TokenWithStats { from: objects, .. }
            | Bring::ExileNoting(objects)
            | Bring::IntoCommandZone(objects) => Operands::of_objects(objects),
            Bring::TokenWithSizeArriving {
                power, toughness, ..
            } => Operands {
                size: Some(power),
                ..Operands::of_players(&Players::You).amount(toughness)
            },
            Bring::CopiesBlocking(player, attackers) => Operands {
                objects: Some(attackers),
                ..Operands::of_players(player)
            },
            Bring::ExileUntilLeaves { objects, anchor } => Operands {
                to: Some(anchor),
                ..Operands::of_objects(objects)
            },
        }
    }
}
