//! "During each player's turn, that player may cast a spell from among the cards they don't own
//! exiled with [this], and mana of any type can be spent to cast it."
//! ([`vellum_card::Governed::OneForeignCastFromLinkedExile`]).
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_kernel::memos::LinkKind;

use super::any_number;
use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

/// The cards in exile that the rule change `id` of the permanent in `maker` lets `player` cast now:
/// those it exiled itself (see CR 607.2a) that `player` doesn't own, on that player's turn. None
/// once they have cast one of them this turn.
pub(super) fn cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (maker, id): (L::Slot, RuleId),
    player: Seat,
) -> Option<Bitboard<L::Slot>> {
    if s.turn().active() != player {
        return None;
    }
    rule_change::unused_by(s, t, maker, id, player)?;
    let exiled = s.linked(LinkKind::ExiledWith, s.object_ref(maker));
    Some(exiled.filter(|slot| s.object(slot).owner() != Some(player)))
}

/// Uses up, for this turn, the permission under which `player` casts the card in `slot`, still in
/// exile, as `face`, if a permanent gives it for one spell on their turn. One that lets the card be
/// cast any number of times with mana of any type is relied on first. The spell is cast whatever
/// becomes of it on the stack, so one that is countered has used it. Says whether it used one up.
/// One test in a game with no permission to cast exiled cards.
#[inline]
pub(super) fn use_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<bool, Full> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return Ok(false);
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
) -> Result<bool, Full> {
    let one =
        |id: RuleId| (t.rule(id).what.exiled_casts()).is_some_and(|terms| terms.one_foreign_spell);
    if !(t.rules_of(RuleKind::CastExiledWithThis).iter()).any(one) {
        return Ok(false);
    }
    let permit =
        rule_change::makers(s, t, RuleKind::CastExiledWithThis).find_map(|(maker, id, _)| {
            (one(id) && cards(s, t, (maker, id), player)?.contains(slot))
                .then(|| rule_change::unused_by(s, t, maker, id, player))
                .flatten()
                .map(|ability| (maker, ability))
        });
    let Some((maker, ability)) = permit else {
        return Ok(false);
    };
    let face = s.copiable(slot).turned(t, face).face(t);
    let otherwise = any_number(s, t, player, Some(face)).any(|(cards, terms)| {
        cards.contains(slot)
            && terms.any_mana
            && !terms.one_foreign_spell
            && !terms.one_spell_each_turn
            && !terms.one_play
            && !terms.pay_life
            && !terms.free
    });
    if otherwise {
        return Ok(false);
    }
    s.mark_ability_used(maker, ability)?;
    Ok(true)
}
