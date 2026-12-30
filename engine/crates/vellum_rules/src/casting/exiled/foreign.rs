//! "During each player's turn, that player may cast a spell from among the cards they don't own
//! exiled with [this], and mana of any type can be spent to cast it."
//! ([`vellum_card::Governed::OneForeignCastFromLinkedExile`]). And "that player may play a land or
//! cast a spell from among cards exiled with [this]", whoever owns them
//! ([`vellum_card::Governed::LinkedPlayOnOwnTurn`]).
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_card::ExiledCasts;
use vellum_kernel::memos::{AbilityKey, LinkKind};

use super::any_number;
use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether `terms` are those of a permission for one card on each player's own turn.
pub(super) const fn is_one_each_turn(terms: ExiledCasts) -> bool {
    terms.one_foreign_spell || terms.one_play_on_own_turn
}

/// The cards in exile that the rule change `id` of the permanent in `maker`, whose terms are
/// `terms`, lets `player` play now: those it exiled itself (see CR 607.2a), on that player's turn, and
/// only the ones `player` doesn't own where it says so. None once they have played one of them this
/// turn.
pub(super) fn cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (maker, id): (L::Slot, RuleId),
    player: Seat,
    terms: ExiledCasts,
) -> Option<Bitboard<L::Slot>> {
    if s.turn().active() != player {
        return None;
    }
    rule_change::unused_by(s, t, maker, id, player)?;
    let exiled = s.linked(LinkKind::ExiledWith, s.object_ref(maker));
    Some(if terms.one_foreign_spell {
        exiled.filter(|slot| s.object(slot).owner() != Some(player))
    } else {
        exiled
    })
}

/// The permanent whose permission for one card on `player`'s turn allows the card in `slot`, with
/// the key its use is kept under and what it says.
fn permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(L::Slot, AbilityKey<L>, ExiledCasts)> {
    let one = |id: RuleId| {
        t.rule(id)
            .what
            .exiled_casts()
            .filter(|&terms| is_one_each_turn(terms))
    };
    if !(t.rules_of(RuleKind::CastExiledWithThis).iter()).any(|id| one(id).is_some()) {
        return None;
    }
    rule_change::makers(s, t, RuleKind::CastExiledWithThis).find_map(|(maker, id, _)| {
        let terms = one(id)?;
        if !cards(s, t, (maker, id), player, terms)?.contains(slot) {
            return None;
        }
        rule_change::unused_by(s, t, maker, id, player).map(|ability| (maker, ability, terms))
    })
}

/// Uses up, for this turn, the permission under which `player` plays the land card in `slot`, still
/// in exile, if a permanent gives it for one card on their turn. The caller has found that no
/// permission for any number of cards allows the play. The permanent, if there is one.
#[cold]
#[inline(never)]
pub(super) fn use_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<Option<L::Slot>, Full> {
    let Some((maker, ability, _)) =
        permitter(s, t, player, slot).filter(|(_, _, terms)| terms.lands)
    else {
        return Ok(None);
    };
    s.mark_ability_used(maker, ability)?;
    Ok(Some(maker))
}

/// Uses up, for this turn, the permission under which `player` casts the card in `slot`, still in
/// exile, as `face`, if a permanent gives it for one card on their turn. One that lets the card be
/// cast any number of times with mana of any type is relied on first. The spell is cast whatever
/// becomes of it on the stack, so one that is countered has used it. The permanent whose permission
/// was used, if one was. One test in a game with no permission to cast exiled cards.
#[inline]
pub(super) fn use_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<Option<L::Slot>, Full> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return Ok(None);
    }
    use_permit(s, t, player, slot, face)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn use_permit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<Option<L::Slot>, Full> {
    let Some((maker, ability, limited)) = permitter(s, t, player, slot) else {
        return Ok(None);
    };
    let face = s.copiable(slot).turned(t, face).face(t);
    let otherwise = any_number(s, t, player, Some(face)).any(|(cards, terms)| {
        cards.contains(slot)
            && (terms.any_mana || (limited.any_color && terms.any_color))
            && !is_one_each_turn(terms)
            && !terms.one_spell_each_turn
            && !terms.one_play
            && !terms.pay_life
            && !terms.free
    });
    if otherwise {
        return Ok(None);
    }
    s.mark_ability_used(maker, ability)?;
    Ok(Some(maker))
}
