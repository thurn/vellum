//! Builders for instructions that let a player cast a card.

use crate::CastBudget;
use crate::continuous::{Duration, FlashbackCost};
use crate::effect::{
    Amount, CastFace, CastTerms, Effect, GraveyardKeyword, KeywordEffect, LibraryRest, Objects,
    Players, Taken,
};

/// [`Effect::GainGraveyardCast`] of flashback: "[cards] gain flashback until end of turn. The
/// flashback cost is equal to its mana cost." A keyword ability granted to a card that is no
/// permanent ([`GraveyardKeyword::Flashback`]). Each card's owner is the player who may cast it.
pub const fn gain_flashback(cards: Objects) -> Effect {
    Effect::GainGraveyardCast {
        objects: cards,
        keyword: GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost),
    }
}

/// [`Effect::GainGraveyardCast`] of flashback for a cost of its own: "[cards] gain flashback {n}
/// until end of turn", as Archmage's Newt gives flashback {0}. It is [`gain_flashback`] with
/// generic mana paid rather than the card's mana cost, so an X in that mana cost is 0 (see CR
/// 107.3b).
pub const fn gain_flashback_for(cards: Objects, generic: u8) -> Effect {
    Effect::GainGraveyardCast {
        objects: cards,
        keyword: GraveyardKeyword::Flashback(FlashbackCost::Generic(generic)),
    }
}

/// [`Effect::GainGraveyardCast`] of flashback for a cost with colored mana: "[cards] gain flashback
/// [cost] until end of turn", as The Fugitive Doctor gives flashback {2}{R}{G}. As with
/// [`gain_flashback_for`], an X in the card's own mana cost is 0 (see CR 107.3b).
pub const fn gain_flashback_paying(cards: Objects, cost: crate::ManaCost) -> Effect {
    Effect::GainGraveyardCast {
        objects: cards,
        keyword: GraveyardKeyword::Flashback(FlashbackCost::Mana(cost)),
    }
}

/// [`Effect::GainGraveyardCast`] of harmonize: "[cards] gain harmonize until end of turn. Its
/// harmonize cost is equal to its mana cost" ([CR 702.180a]): "“You may cast this card from your
/// graveyard by paying [cost] and tapping up to one untapped creature you control rather than
/// paying this spell’s mana cost,”". Each card's owner is the player who may cast it, and an X
/// in its mana cost is announced as for any other cast.
///
/// [CR 702.180a]: https://yawgatog.com/resources/magic-rules/#R702180a
pub const fn gain_harmonize(cards: Objects) -> Effect {
    Effect::GainGraveyardCast {
        objects: cards,
        keyword: GraveyardKeyword::Harmonize,
    }
}

/// [`Effect::PermitCast`]: "[player] may cast [cards] [duration]", on `terms`, which hold what it
/// says of a spell cast this way.
///
/// It is a permission ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect
/// allows that player to cast it and no rule or effect prohibits that player from casting it."
/// It is about each card where it is, so it ends when the card leaves that zone
/// (see [CR 400.7]), which is the whole of "for as long as that card remains exiled"
/// ([`Duration::Indefinite`]); "this turn" is [`Duration::EndOfTurn`].
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
pub const fn permit_cast(
    player: Players,
    cards: Objects,
    duration: Duration,
    terms: CastTerms,
) -> Effect {
    Effect::PermitCast {
        player,
        cards,
        duration,
        terms,
    }
}

/// "[The cards] become foretold", of cards that an instruction before exiled face down
/// ([CR 702.143d]): "If an effect states that a card in exile becomes foretold, that card becomes a
/// foretold card." Its owner may cast it on a later turn for any foretell cost it has. A card with
/// none is foretold, but can't be cast so. The Foretold Soldier.
///
/// [CR 702.143d]: https://yawgatog.com/resources/magic-rules/#R702143d
pub const fn become_foretold(owner: Players, cards: Objects) -> Effect {
    permit_cast(owner, cards, Duration::Indefinite, CastTerms::FORETOLD)
}

/// "[The cards] become foretold. Its foretell cost is its mana cost reduced by {2}", of cards that
/// an instruction before exiled face down ([CR 702.143d]): "That effect may give the card a foretell
/// cost." The cost is of the face cast, and the card's owner may pay it or any foretell cost the card
/// has of its own ([CR 702.143a]): "by paying any foretell cost it has". No player foretold the card,
/// so nothing that waits for a player to foretell triggers. Ethereal Valkyrie.
///
/// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
/// [CR 702.143d]: https://yawgatog.com/resources/magic-rules/#R702143d
pub const fn become_foretold_for_less(owner: Players, cards: Objects) -> Effect {
    permit_cast(
        owner,
        cards,
        Duration::Indefinite,
        CastTerms::FORETOLD_FOR_LESS,
    )
}

/// [`Effect::PermitCast`]: "[player] may play that card this turn", bound to the card or cards
/// that the last mill instruction of this resolution milled ([`Objects::Milled`]), including
/// playing a milled land card ([CR 701.18b], [CR 701.17c]).
///
/// Each milled card gets its own permission tied to that incarnation ([CR 400.7]), so a card that
/// leaves the graveyard or exile and returns loses its permission, and an empty mill grants none.
/// Ark of Hunger, Tablet of Discovery.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c
/// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
pub const fn permit_milled_this_turn(player: Players) -> Effect {
    permit_cast(
        player,
        Objects::Milled,
        Duration::EndOfTurn,
        CastTerms::PLAIN.played().worded_this_turn(),
    )
}

/// [`Effect::PermitCast`]: "For each of [cards], its owner may play it until the end of their
/// next turn." Each card's owner receives an independent permission expiring in the cleanup step
/// of that owner's next turn ([CR 611.2a], [CR 701.18b]), bound to that incarnation of the card
/// ([CR 400.7]). Suspend Aggression.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
/// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
pub const fn owners_may_play_until_next_end(cards: Objects) -> Effect {
    permit_cast(
        Players::OwnerOf(cards),
        cards,
        Duration::EndOfTheirNextTurn,
        CastTerms::PLAIN.played(),
    )
}

/// [`Effect::PermitCastFreeFor`]: "[player] may play [cards] [duration]. You may cast [`free_for`]
/// spells this way without paying their mana costs", on `terms`, as Nahiri, Forged in Fury says of
/// Equipment spells.
///
/// It is [`permit_cast`] with one more way to cast the spells `free_for` accepts, which is read of
/// each face that could be cast. Paying nothing is an alternative cost ([CR 118.9]): "An
/// alternative cost is a cost listed in a spell's text, or applied to it from another effect, that
/// its controller may pay rather than paying the spell's mana cost." So the player may pay the
/// mana cost instead, which lets them choose an X that a free cast makes 0 (see CR 107.3b).
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
pub const fn permit_play_free_for(
    player: Players,
    cards: Objects,
    duration: Duration,
    terms: &'static CastTerms,
    free_for: &'static crate::Filter,
) -> Effect {
    Effect::PermitCastFreeFor {
        player,
        cards,
        duration,
        terms,
        free_for,
    }
}

/// [`Effect::Discover`] by the controller: "discover [value]" ([CR 701.57a]): "“Discover N” means
/// “Exile cards from the top of your library until you exile a nonland card with mana value N or
/// less. You may cast that card without paying its mana cost if the resulting spell’s mana value
/// is less than or equal to N. If you don’t cast it, put that card into your hand. Put the
/// remaining exiled cards on the bottom of your library in a random order.”" Monstrous Vortex.
///
/// `value` is read once, before any card is exiled.
///
/// [CR 701.57a]: https://yawgatog.com/resources/magic-rules/#R70157a
pub const fn discover(value: Amount) -> Effect {
    discover_by(Players::You, value)
}

/// [`Effect::Discover`] by another player: "that player discovers [value]". They exile the cards of
/// their own library and choose whether to cast the discovered card. Zoyowa's Justice.
pub const fn discover_by(player: Players, value: Amount) -> Effect {
    Effect::Discover {
        player,
        value,
        then: None,
    }
}

/// [`discover`], and then an instruction about the discovered card ([CR 701.57c]): "If the final
/// card exiled during the process described in rule 701.57a has mana value N or less, it is the
/// “discovered card,” regardless of whether it was cast or put into a player’s hand."
///
/// `then` runs once the whole process is complete, and only if a card was discovered. It reads
/// that card's mana value, as it was in exile, as [`Amount::ThatMany`]. Hit the Mother Lode's "If
/// the discovered card's mana value is less than 10, create a number of tapped Treasure tokens
/// equal to the difference" is [`Amount::Difference`] of 10 and that.
///
/// [CR 701.57c]: https://yawgatog.com/resources/magic-rules/#R70157c
pub const fn discover_then(value: Amount, then: &'static Effect) -> Effect {
    Effect::Discover {
        player: Players::You,
        value,
        then: Some(then),
    }
}

/// [`Effect::MayCast`] for nothing: "[player] may cast [card] without paying its mana cost".
///
/// "[Player] may cast [card]" on `terms`, such as "without paying its mana cost"
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)): "If an effect
/// specifically instructs or allows a player to cast a spell during resolution, they do
/// so by following the steps in rules 601.2a-i, except no player receives priority after
/// it's cast." The player may choose one cast from the cards the expression names,
/// except that "the exiled card" ([`Objects::ExiledWithThis`]) offers each card exiled
/// ([`CastTerms::each_card`]); "a spell from among cards exiled with this" is [`may_cast_on`].
/// Without its mana cost the card is cast for an alternative cost
/// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)). The free cast can
/// require the resulting spell's mana value to be less than `free_below`.
///
/// With `copy`, "copy [card]. [Player] may cast the copy": the player chooses among the
/// cards, and a copy of the card chosen is made in its zone and cast ([CR 707.12]): "the copy
/// is created in the same zone the object is in and then cast while another spell or
/// ability is resolving." A copy not cast would cease to exist at once, so none is made
/// for a player who declines.
///
/// `face` says which way up the card is cast ([`CastFace`]). With `within_x`, only a card
/// "whose mana cost could be paid by some amount of, or all of, the mana you spent on
/// {X}" is offered: the activated ability resolving had {X} in its cost, and both the
/// amount and the kinds of mana spent on it count.
///
/// [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
pub const fn may_cast_free(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: free_terms(card),
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] that can't be declined: "[player] casts [card] without paying its mana cost
/// if able" ([`CastTerms::mandatory`]). A player with a legal way to cast it for no mana, or whose
/// unspent mana covers what it costs, takes one. They may decline where every way needs more mana
/// ([CR 118.3c]): "Activating mana abilities is not mandatory, even if paying a cost is." A card
/// not cast stays where it is. Wild Evocation.
///
/// [CR 118.3c]: https://yawgatog.com/resources/magic-rules/#R1183c
pub const fn cast_if_able_free(player: Players, card: Objects) -> Effect {
    may_cast_on(
        player,
        card,
        &CastTerms {
            mandatory: true,
            ..CastTerms::FREE
        },
    )
}

/// [`Effect::MayCast`] that plays and can't be declined: "The player plays that card if able. While
/// doing so, the player can activate mana abilities only if they're from lands that player controls
/// and only if mana they produce is spent" ([`CastTerms::mana_only_from_lands`]). A land is played if
/// the player could play one now ([CR 305.3]): "A player can't play a land, for any reason, if it
/// isn't their turn." Anything else is cast for its normal costs, whatever its type says about when
/// ([CR 608.2g]): "If an effect specifically instructs or allows a player to cast a spell during
/// resolution, they do so by following the steps in rules 601.2a-i". A player who can pay does, with
/// their lands' mana too. A card that can't be played stays where it is. Word of Command.
///
/// [CR 305.3]: https://yawgatog.com/resources/magic-rules/#R3053
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
pub const fn must_play_with_lands_mana(player: Players, card: Objects) -> Effect {
    const TERMS: &CastTerms = &CastTerms {
        mandatory: true,
        ..CastTerms::PLAIN.mana_only_from_lands()
    };
    Effect::MayCast {
        player,
        card,
        terms: TERMS,
        free_below: None,
        copy: false,
        face: CastFace::Played,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] on `terms`: "[player] may cast [card]", "and mana of any type can be spent
/// to cast that spell" ([`CastTerms::any_mana`]), "without paying its mana cost"
/// ([`CastTerms::free`]), "If that spell would be put into your graveyard, exile it instead"
/// ([`CastTerms::exiled_instead`]), or "If that spell would be put into a graveyard, put it on the
/// bottom of its owner's library instead" ([`CastTerms::bottomed_instead`]). An offer can say no
/// other term.
pub const fn may_cast_on(player: Players, card: Objects, terms: &'static CastTerms) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms,
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] that plays: "[player] may play [card] without paying its mana cost",
/// a land as a land play and anything else as a spell ([`CastFace::Played`]). "The exiled card"
/// ([`Objects::ExiledWithThis`]) offers each card exiled ([`CastTerms::each_card`]).
pub const fn may_play_free(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: free_terms(card),
        free_below: None,
        copy: false,
        face: CastFace::Played,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`may_play_free`] of one card however many the expression names: "you may play one of them
/// without paying its mana cost". Evercoat Ursine.
pub const fn may_play_one_free(player: Players, cards: Objects) -> Effect {
    Effect::MayCast {
        player,
        card: cards,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Played,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// The terms of a free offer of `card`: see [`CastTerms::each_card`].
const fn free_terms(card: Objects) -> &'static CastTerms {
    if matches!(card, Objects::ExiledWithThis) {
        &CastTerms::FREE_EACH_CARD
    } else {
        &CastTerms::FREE
    }
}

/// [`Effect::MayCast`] of a copy: "copy [card]. [Player] may cast the copy without paying its
/// mana cost".
pub const fn may_cast_copy_free(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: free_terms(card),
        free_below: None,
        copy: true,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] of a copy on `terms`: "copy [card]. [Player] may cast the copy", as Wizard's
/// Spellbook's "by paying {1} rather than paying its mana cost" ([`CastTerms::instead`]).
pub const fn may_cast_copy_on(player: Players, card: Objects, terms: &'static CastTerms) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms,
        free_below: None,
        copy: true,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// Cipher ([`KeywordEffect::Cipher`]), the last instruction of a spell that has it: "Cipher (Then you
/// may exile this spell card encoded on a creature you control. Whenever that creature deals combat
/// damage to a player, its controller may cast a copy of the encoded card without paying its mana
/// cost.)" Hidden Strings.
pub const fn cipher() -> Effect {
    Effect::Keyword(&KeywordEffect::Cipher)
}

/// [`Effect::MayCast`] of a card chosen by the mana spent on X, cast face down: "[player] may
/// choose [card] whose mana cost could be paid by some amount of, or all of, the mana you
/// spent on {X}. If [they] do, [they] may cast that card face down as a 2/2 creature spell
/// without paying its mana cost", whose permanent is turned face up as it would be used
/// ([`CastFace::DownTurnedUpWhenUsed`]).
pub const fn may_cast_face_down_within_x(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::DownTurnedUpWhenUsed,
        within_x: true,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] of copies of several cards, on `terms`: "Copy [cards]. [Player] may cast any
/// number of the copies" ([CR 707.12]): "the copy is created in the same zone the object is in and
/// then cast while another spell or ability is resolving." The player casts one after another, in
/// any order, each following every step of casting before the next is offered, until they stop or
/// none left can be cast. A copy is made as its card is chosen, so those not cast are never
/// made, which no player can tell from copies that cease to exist. A copy of a permanent card
/// becomes a token. The Tale of Tamiyo, whose copies are paid for ([`CastTerms::PLAIN`]).
///
/// [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
pub const fn may_cast_any_number_of_copies(
    player: Players,
    cards: Objects,
    terms: &'static CastTerms,
) -> Effect {
    Effect::MayCast {
        player,
        card: cards,
        terms,
        free_below: None,
        copy: true,
        face: CastFace::Up,
        within_x: false,
        any_number: true,
        instead: None,
    }
}

/// [`Effect::MayCast`] of several cards with no mana value limit: "[player] may cast any number
/// of spells from [cards] without paying their mana costs". The player casts one after another
/// as the ability resolves ([CR 608.2g], quoted on [`may_cast_free`]), until they decline or no
/// card left can be cast. Aetherflux Conduit.
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
pub const fn may_cast_any_number_of_free(player: Players, cards: Objects) -> Effect {
    Effect::MayCast {
        player,
        card: cards,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: true,
        instead: None,
    }
}

/// [`may_cast_on`] a free cast whose spell's mana value is less than `below`: "[player] may cast
/// [card] with mana value X or less without paying its mana cost" is `Amount::Plus(1, &X)`. The
/// limit is read of the spell that would be cast, not of the card ([CR 601.3e]).
///
/// [CR 601.3e]: https://yawgatog.com/resources/magic-rules/#R6013e
pub const fn may_cast_below(
    player: Players,
    card: Objects,
    terms: &'static CastTerms,
    below: Amount,
) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms,
        free_below: Some(below),
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

/// [`Effect::MayCast`] of several cards: "[player] may cast any number of spells with mana value
/// less than [below] from among [cards] without paying their mana costs". The player casts one
/// of the cards after another as the ability resolves, each following every step of casting
/// before the next is offered ([CR 608.2g], quoted on [`may_cast_free`]), until they decline or
/// no card left can be cast. "Mana value X or less" is `Amount::Plus(1, &X)`. A land can't be
/// played so, and the cards not cast stay where they are. Kotis, the Fangkeeper.
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
pub const fn may_cast_any_number_free(player: Players, cards: Objects, below: Amount) -> Effect {
    Effect::MayCast {
        player,
        card: cards,
        terms: &CastTerms::FREE,
        free_below: Some(below),
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: true,
        instead: None,
    }
}

/// [`Effect::MayCast`] of several cards that plays: "[player] may play lands and cast spells from
/// among [cards] without paying their mana costs". The player plays one of the cards after another
/// as the ability resolves, a land as a land play and anything else as a spell
/// ([`CastFace::Played`]), until they decline or no card left can be played. The cards not played
/// stay where they are, and nothing lets them be played later. Gix, Yawgmoth Praetor.
pub const fn may_play_any_number_free(player: Players, cards: Objects) -> Effect {
    Effect::MayCast {
        player,
        card: cards,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Played,
        within_x: false,
        any_number: true,
        instead: None,
    }
}

/// [`Effect::MayCastUpTo`]: "[player] may cast up to [max] spells from among [cards] without
/// paying their mana costs". The casts are made one after another as the ability resolves, as
/// [`may_cast_any_number_free`] makes them, and no more than `max` of them. Plargg and Nassari.
pub const fn may_cast_up_to_free(player: Players, cards: Objects, max: u8) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: max,
            total_mana_value: None,
            within_x: false,
            copy: false,
            if_able: false,
            again: false,
        },
    }
}

/// [`may_cast_up_to_free`] on `terms`: "You may cast up to one target instant card and/or up to one
/// target sorcery card from your graveyard ... without paying their mana costs. If a spell cast this
/// way would be put into your graveyard, exile it instead." `cards` are the targets of both kinds,
/// `Objects::And(&target(), &nth_target(1))`, in which a card that is both targets is offered once.
/// Finale of Promise.
pub const fn may_cast_up_to_on(
    player: Players,
    cards: Objects,
    terms: &'static CastTerms,
    max: u8,
) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms,
        max: CastBudget {
            spells: max,
            total_mana_value: None,
            within_x: false,
            copy: false,
            if_able: false,
            again: false,
        },
    }
}

/// [`may_cast_up_to_free`] on `terms`, limited also by what the spells' mana values add up to:
/// "[player] may cast up to [max] spells with total mana value [total] or less from among
/// [cards] without paying their mana costs". Invoke Calamity.
pub const fn may_cast_up_to_total(
    player: Players,
    cards: Objects,
    terms: &'static CastTerms,
    max: u8,
    total: u8,
) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms,
        max: CastBudget {
            spells: max,
            total_mana_value: Some(total),
            within_x: false,
            copy: false,
            if_able: false,
            again: false,
        },
    }
}

/// [`may_cast_any_number_free`], limited by what the spells' mana values add up to: "[player] may
/// cast any number of spells from among [cards] with total mana value X or less without paying
/// their mana costs". Rod of Absorption.
pub const fn may_cast_any_number_within_x(player: Players, cards: Objects) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: CastBudget::ANY_NUMBER,
            total_mana_value: None,
            within_x: true,
            copy: false,
            if_able: false,
            again: false,
        },
    }
}

/// [`may_cast_any_number_of_copies`], limited by what the spells' mana values add up to: "copy
/// [cards]. [Player] may cast any number of spells with total mana value [total] or less from
/// among the copies without paying their mana costs". A permanent spell cast this way becomes a
/// token as it resolves (see CR 707.10f). Uldaros Theorix.
pub const fn may_cast_copies_free_up_to_total(
    player: Players,
    cards: Objects,
    total: u8,
) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: CastBudget::ANY_NUMBER,
            total_mana_value: Some(total),
            within_x: false,
            copy: true,
            if_able: false,
            again: false,
        },
    }
}

/// [`may_cast_copies_free_up_to_total`] limited by number: "copy [cards]. [Player] may cast up
/// to [max] of the copies without paying their mana costs". Baron Helmut Zemo.
pub const fn may_cast_copies_free_up_to(player: Players, cards: Objects, max: u8) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: max,
            total_mana_value: None,
            within_x: false,
            copy: true,
            if_able: false,
            again: false,
        },
    }
}

/// [`Effect::MayCastUpTo`] with [`CastBudget::if_able`]: "copy [cards]. [Player] casts the copies
/// if able without paying their mana costs". Every copy that can be cast is, one after another
/// in the order the player picks
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)). Spelltwine.
pub const fn cast_copies_free_if_able(player: Players, cards: Objects) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: u8::MAX,
            total_mana_value: None,
            within_x: false,
            copy: true,
            if_able: true,
            again: false,
        },
    }
}

/// [`Effect::MayCastUpTo`] with [`CastBudget::if_able`] for a single card: "[player] casts [card]
/// without paying its mana cost if able". There is no option to decline when the card can be cast;
/// if it cannot be cast, it stays in its zone.
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)). Omen Machine.
pub const fn cast_free_if_able(player: Players, card: Objects) -> Effect {
    Effect::MayCastUpTo {
        player,
        cards: card,
        terms: &CastTerms::FREE,
        max: CastBudget {
            spells: 1,
            total_mana_value: None,
            within_x: false,
            copy: false,
            if_able: true,
            again: false,
        },
    }
}

/// [`Taken::RevealMayCastFreeAtMost`]: "[player] reveals the top [look] cards of their library.
/// You may cast a spell with mana value [bound] or less from among them without paying its
/// mana cost. Put the rest [rest]". Sunbird's
/// Invocation.
pub const fn dig_reveal_may_cast_free_at_most(
    player: Players,
    look: Amount,
    at_most: &'static Amount,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look,
        take: Taken::RevealMayCastFreeAtMost(at_most),
        top: 0,
        top_optional: false,
        rest,
    }
}
