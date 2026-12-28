//! Haunt ([CR 702.55]): exiling a dying permanent's or resolving spell's card haunting a
//! target creature.
//!
//! The exiled card remembers the haunted permanent ([`Memo::Haunts`](vellum_kernel::memos::Memo::Haunts)).
//! When that permanent dies, look-back trigger matching checks `haunts()`
//! (`stack::trigger::look_back`) so the exiled card's ability triggers even if the permanent
//! changed controller or stopped being a creature ([CR 702.55b], [CR 702.55c]).
//!
//! [CR 702.55]: https://yawgatog.com/resources/magic-rules/#R70255
//! [CR 702.55b]: https://yawgatog.com/resources/magic-rules/#R70255b
//! [CR 702.55c]: https://yawgatog.com/resources/magic-rules/#R70255c

use vellum_card::{Objects, SpecIx};
use vellum_kernel::memos::LinkKind;

use crate::actions::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::linked;
use crate::state::Zone;

/// [`KeywordEffect::Haunt`](vellum_card::KeywordEffect::Haunt) ([CR 702.55a]): "exile it
/// haunting target creature."
///
/// Finds the card (or cards, for a merged permanent; see CR 731.3c) in the graveyard it went to,
/// comparing incarnation so a card that left and returned is not exiled (see CR 400.7). Tokens
/// and spell copies are not cards and do nothing. Links each exiled card to the target creature
/// only if it reached exile and the target is still on the battlefield.
///
/// [CR 702.55a]: https://yawgatog.com/resources/magic-rules/#R70255a
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let Some(target) = run.scene().objects(Objects::Target(SpecIx::new(0))).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let s = &*game.state;
    let info = resolution.entry.info().copied().unwrap_or_default();
    let candidates = if info.carries_group() {
        // A merged permanent's cards went to a graveyard together (see CR 731.3c).
        s.in_zone(Zone::Graveyard)
            .filter(|slot| s.carries_as_moved(info, s.object_ref(slot)))
    } else if let Some(left) = info.object {
        // A permanent's haunt trigger finds the new object in the graveyard (see CR 400.7e).
        if s.object(left.slot).zone() == Zone::Graveyard
            && s.carries_as_moved(info, s.object_ref(left.slot))
        {
            Bitboard::single(left.slot)
        } else {
            Bitboard::EMPTY
        }
    } else if let Some(source) = resolution.entry.source() {
        // A spell's haunt trigger triggered from the graveyard with the card's current ref.
        if s.is_current(source) && s.object(source.slot).zone() == Zone::Graveyard {
            Bitboard::single(source.slot)
        } else {
            Bitboard::EMPTY
        }
    } else {
        Bitboard::EMPTY
    };
    let cards = s.only_cards(candidates);
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let host = s.object_ref(target);
    let player = resolution.entry.controller();
    exile::exile(game, player, cards)?;
    let exiled = cards & game.state.in_zone(Zone::Exile);
    if !exiled.is_empty()
        && game.state.is_current(host)
        && game.state.object(host.slot).on_battlefield()
    {
        linked::link(game, exiled, host, LinkKind::Haunts)?;
    }
    Ok(run.now_exiled(exiled)?)
}
