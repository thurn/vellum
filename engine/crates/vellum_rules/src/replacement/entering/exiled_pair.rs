//! "As this enters, you may exile two creature cards from graveyards. If you do, it enters as a copy
//! of one of those cards with a number of additional +1/+1 counters on it equal to the power of the
//! other card" ([`vellum_card::Rewrite::CopyOneExilePair`]): whether to, which two cards, their
//! exile and which of them to copy.
//!
//! Implements: CR 614.13a
//!
//! [CR 614.13a]: https://yawgatog.com/resources/magic-rules/#R61413a

use vellum_card::{Filter, Prompt, Purpose};
use vellum_kernel::Number as _;

use super::super::answer;
use super::super::entry_choice::{agrees, exile};
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, collapse};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// The cards in every graveyard that `filter` accepts for `player`. Neither the permanent entering
/// from `slot` nor another object of `batch`, the objects that move with it, is one
/// ([CR 614.13a]): "You can't choose the object that will become that permanent or any other object
/// entering or leaving any zone at the same time that object is entering."
///
/// [CR 614.13a]: https://yawgatog.com/resources/magic-rules/#R61413a
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    filter: &Filter,
    batch: &[L::Slot],
) -> Bitboard<L::Slot> {
    let words = crate::card::Words::NONE;
    s.only_cards(s.in_zone(Zone::Graveyard)).filter(|card| {
        card != slot && !batch.contains(&card) && filter.matches(s, t, card, player, &words)
    })
}

/// The card to copy, and the +1/+1 counters for the other.
type Elected<L> = (<L as Layout>::Slot, <L as Layout>::Count);

/// Has `player`, who will control the permanent in `slot`, exile two cards or none, and then choose
/// which of the two it copies: that card, in exile, and the power of the other, or nothing where
/// they exile none. With fewer than two cards to exile they are not asked, and with exactly two the
/// yes names both. The power is read once both are in exile, where an ability that defines it works
/// too (see CR 604.3), and one below zero counts as zero (see CR 107.1b).
#[cold]
#[inline(never)]
pub(super) fn elect<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, player): (L::Slot, Seat),
    filter: &Filter,
    batch: &[L::Slot],
) -> Result<Option<Elected<L>>, Full> {
    const PAIR: u32 = 2;
    let able = candidates(s, t, slot, player, filter, batch);
    if s.unstacked(able).count() < PAIR || !agrees(s, sink, slot, player)? {
        return Ok(None);
    }
    let about = Bitboard::single(slot);
    let mut picked = Bitboard::EMPTY;
    while s.unstacked(picked).count() < PAIR {
        let (left, wanted) = (able & !picked, PAIR - s.unstacked(picked).count());
        if s.unstacked(left).count() == wanted {
            picked = able;
            break;
        }
        let most = u16::try_from(wanted).unwrap_or(1);
        let prompt = Prompt::new(Purpose::ExileCost).most(most);
        let d = Decision::objects(
            player,
            DecisionKind::ChooseObject,
            collapse(s, left),
            prompt,
        )
        .about(about);
        let Some(card) = d.candidates.object(answer(s, sink, &d)?) else {
            return Ok(None);
        };
        picked.insert(card);
    }
    exile(s, t, sink, slot, player, picked)?;
    let exiled = picked & s.in_zone(Zone::Exile);
    // "If you do": only if both were exiled.
    if s.unstacked(exiled).count() < PAIR {
        return Ok(None);
    }
    layers::refresh(s, t, sink)?;
    let prompt = Prompt::new(Purpose::EnterAsCopy).most(1);
    let d = Decision::objects(
        player,
        DecisionKind::ChooseObject,
        collapse(s, exiled),
        prompt,
    )
    .about(about);
    let Some(copied) = d.candidates.object(answer(s, sink, &d)?) else {
        return Ok(None);
    };
    let other = s.unstacked(exiled & !Bitboard::single(copied)).sole();
    let power = other.map_or(0, |other| s.power(t, other).to_i64().max(0));
    let counters = L::Count::try_from_i64(power).ok_or(Full::here())?;
    Ok(Some((copied, counters)))
}
