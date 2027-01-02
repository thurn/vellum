//! Exiled cards that may be cast or played though no permanent's linked ability exiled them: those
//! whose own face says so, and those that a permanent lets its controller play from among all the
//! cards in exile, as often as they like or once each turn.
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_card::{CastingOption, ExiledCasts, Governed};
use vellum_kernel::memos::AbilityKey;

use super::{any_number, castable_faces, lands_after_spell};
use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx};
use crate::continuous::rule_change;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Permission, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// A printed permission works in face-up exile, and only for the face that prints it.
/// See [CR 113.6b]: "An ability that states which zones it functions in functions only from
/// those zones." With no face chosen yet, any castable face makes the card a candidate.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
pub(super) fn printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<&Face>,
) -> bool {
    if !t.can(Capability::CastsSelfFromExile) {
        return false;
    }
    let object = s.object(slot);
    let permits = |face: &Face| {
        face.casting
            .iter()
            .any(|option| matches!(option, CastingOption::FromExile))
    };
    object.zone() == Zone::Exile
        && object.owner() == Some(player)
        && !object.face().is_face_down()
        && face.map_or_else(|| castable_faces(s, t, slot).any(permits), permits)
}

/// Whether the card in `slot` lets its owner cast it from exile as `face` on terms no worse than
/// those of `other`, an effect's permission: that effect may add to the cost, ask for life or use
/// up a number of casts, as Elite Spellbinder makes the card it exiled cost {2} more. The player
/// chooses which permission to use (see CR 601.3), and would take the card's own. An effect that
/// waives the mana cost, or widens which mana pays it, still offers something more. One test in a
/// game with no such card.
#[inline]
pub(in crate::casting) fn prefers_printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    other: Permission<L>,
) -> bool {
    t.can(Capability::CastsSelfFromExile)
        && !other.waives_mana_cost()
        && other.spends.change().is_none()
        && printed_as(s, t, other.player, slot, face)
}

/// [`printed`] for one face of the card by its index.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn printed_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    let face = s.copiable(slot).turned(t, face).face(t);
    printed(s, t, player, slot, Some(face))
}

/// The exiled cards each permanent lets `player` play whoever exiled them
/// ([`Governed::PlayFromExile`], [`Governed::CastFromExile`]), with what it says of casting them.
pub(super) fn playable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    rule_change::makers(s, t, RuleKind::PlayFromExile)
        .filter(move |&(_, _, you)| you == player)
        .filter_map(move |(maker, id, you)| {
            let what = t.rule(id).what;
            let (cards, terms) = if let Governed::PlayFromExile { cards, any_mana } = what {
                let terms = ExiledCasts {
                    any_mana,
                    ..PLAYABLE
                };
                (cards, terms)
            } else if let Governed::CastFromExile {
                cards,
                snow_as_any_color,
            } = what
            {
                let terms = ExiledCasts {
                    snow_as_any_color,
                    lands: false,
                    ..PLAYABLE
                };
                (cards, terms)
            } else {
                return None;
            };
            Some((accepted(s, t, maker, you, cards), terms))
        })
}

/// A permission to play cards, lands too, for their own costs.
pub(super) const PLAYABLE: ExiledCasts = ExiledCasts {
    lands: true,
    ..ExiledCasts::PLAIN
};

/// The cards in exile that `cards` accepts, read for `you`, who controls the permanent in `maker`.
pub(super) fn accepted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    you: Seat,
    cards: vellum_card::Filter,
) -> Bitboard<L::Slot> {
    let words = s.words_of(maker);
    (s.players().in_seat_order())
        .fold(Bitboard::EMPTY, |all, owner| {
            all | s.zone(ZoneKey::Of(owner, Zone::Exile))
        })
        .filter(|slot| cards.matches(s, t, slot, you, &words))
}

/// A permanent that lets a player play one card from exile this turn, with the key of its ability.
pub(super) type Permitter<L> = (<L as Layout>::Slot, AbilityKey<L>);

/// The permanents whose permission to play one card from exile each turn `player` has not used this
/// turn ([`Governed::PlayFromExileOnceEachTurn`]), one for each such rule change, with the cards it
/// is for and whether mana may be spent on them as though it were mana of any color. "If it was exiled
/// by an ability you controlled" asks who controlled the ability as it exiled the card
/// ([`State::exiled_by_ability_of`]), whatever has become of its source.
pub(super) fn once_each_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Permitter<L>, Bitboard<L::Slot>, bool)> {
    let rules = if t.can(Capability::ReadsExilers) {
        t.rules_of(RuleKind::PlayFromExile)
    } else {
        crate::state::Rules::NONE
    };
    rules.iter().filter_map(move |id| {
        let Governed::PlayFromExileOnceEachTurn { cards, any_color } = t.rule(id).what else {
            return None;
        };
        let permitter = rule_change::unused_this_turn(s, t, RuleKind::PlayFromExile, id, player)?;
        let cards = accepted(s, t, permitter.0, player, cards)
            .filter(|slot| s.exiled_by_ability_of(slot, player));
        Some((permitter, cards, any_color))
    })
}

/// Uses up the permission for one card each turn that `player` relies on to play the card in `slot`,
/// still in exile, as `face`, or as a land if none is given. One that lets it be played any number of
/// times is relied on first, unless only the permission for each turn lets mana be spent on the spell
/// as though it were mana of any color. The player would choose (see CR 601.3). One test in a game
/// with no such permission.
#[inline]
pub(in crate::casting) fn use_once_each_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<bool, Full> {
    if !t.can(Capability::ReadsExilers) || s.object(slot).zone() != Zone::Exile {
        return Ok(false);
    }
    use_permitter(s, t, player, slot, face)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn use_permitter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<bool, Full> {
    let Some((permitter, _, any_color)) =
        once_each_turn(s, t, player).find(|(_, cards, _)| cards.contains(slot))
    else {
        return Ok(false);
    };
    let face = face.map(|face| s.copiable(slot).turned(t, face).face(t));
    let unlimited = |terms: &ExiledCasts| {
        if face.is_some() {
            !terms.pay_life
                && !terms.free
                && !terms.one_play
                && (terms.any_mana || terms.any_color || !any_color)
        } else {
            terms.lands && !terms.one_play
        }
    };
    if face.is_none() && lands_after_spell(s, t, player).contains(slot) {
        return Ok(false);
    }
    if (face.is_some() && !any_color && printed(s, t, player, slot, face))
        || any_number(s, t, player, face)
            .any(|(cards, terms)| cards.contains(slot) && unlimited(&terms))
    {
        return Ok(false);
    }
    let (maker, ability) = permitter;
    s.mark_ability_used(maker, ability)?;
    Ok(true)
}
