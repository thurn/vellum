//! Builders for instructions that let a player cast a card.

use crate::continuous::Duration;
use crate::effect::{CastFace, CastTerms, Effect, Objects, Players};

/// [`Effect::GainFlashback`]: "[cards] gain flashback until end of turn. The flashback cost
/// is equal to its mana cost."
pub const fn gain_flashback(cards: Objects) -> Effect {
    Effect::GainFlashback(cards)
}

/// [`Effect::PermitCast`]: "[player] may cast [cards] [duration]", on `terms`.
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

/// [`Effect::MayCast`] for nothing: "[player] may cast [card] without paying its mana cost".
///
/// "[Player] may cast [card]" on `terms`, such as "without paying its mana cost"
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)): "If an effect
/// specifically instructs or allows a player to cast a spell during resolution, they do
/// so by following the steps in rules 601.2a-i, except no player receives priority after
/// it's cast." The player may choose one cast from the cards the expression names.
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
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
    }
}

/// [`Effect::MayCast`] on `terms`: "[player] may cast [card]", "and mana of any type can be spent
/// to cast that spell" ([`CastTerms::any_mana`]), "without paying its mana cost"
/// ([`CastTerms::free`]), "If that spell would be put into your graveyard, exile it instead"
/// ([`CastTerms::exiled_instead`]). An offer can say no other term.
pub const fn may_cast_on(player: Players, card: Objects, terms: &'static CastTerms) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms,
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
    }
}

/// [`Effect::MayCast`] that plays: "[player] may play [card] without paying its mana cost",
/// a land as a land play and anything else as a spell ([`CastFace::Played`]).
pub const fn may_play_free(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Played,
        within_x: false,
    }
}

/// [`Effect::MayCast`] of a copy: "copy [card]. [Player] may cast the copy without paying its
/// mana cost".
pub const fn may_cast_copy_free(player: Players, card: Objects) -> Effect {
    Effect::MayCast {
        player,
        card,
        terms: &CastTerms::FREE,
        free_below: None,
        copy: true,
        face: CastFace::Up,
        within_x: false,
    }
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
    }
}
