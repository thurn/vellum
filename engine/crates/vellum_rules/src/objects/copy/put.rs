//! Placing a spell copy onto the stack and raising its copy event (see [CR 707.10]).
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//!
//! Implements: CR 700.2f, CR 700.2g

use vellum_card::ModePicks;
use vellum_kernel::Number as _;
use vellum_kernel::memos::Memo;
use vellum_kernel::stacks::TriggerBatch as _;

use super::TARGETED_BATCH_CAP;
use crate::casting;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;
use crate::replacement::event::{self, Event, EventKind, MatchedEvent, Reason};
use crate::state::{ObjectRef, Shares, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};

/// Puts a copy (or a batch of `batch_count` identical copies in `Large`) with the copiable values
/// `what` and the entry `copy` (the original's, its targets chosen) on the stack under
/// `controller`'s control, in a free slot of the shared pool. Returns its slot. [`Full`] if the
/// pool or the stack has no room: the game then moves to the large layout, which has more of both.
/// `from` is the spell copied, whose choices made as it was cast (the times it was kicked, the
/// cards spliced onto it, the opponent promised its gift) the copy keeps. It is passed apart
/// from `copy`, whose object choosing new targets has already cleared.
#[allow(clippy::too_many_arguments)]
pub(super) fn put_copy<L: Layout>(
    game: &mut Game<'_, L>,
    from: Option<ObjectRef<L>>,
    controller: Seat,
    what: Copiable<L>,
    mut copy: StackEntry<L>,
    modes: ModePicks,
    shares: Shares<L>,
    batch_count: u64,
) -> Result<L::Slot, Full> {
    let (s, t) = (&mut *game.state, game.table);
    let original = from.filter(|&original| s.is_current(original));
    // A spell that has left the stack is copied as it last was there (see CR 608.2h).
    let departed = from
        .filter(|_| original.is_none())
        .and_then(|spell| s.departed_spell(spell));
    let departed_gift = departed.and_then(|row| row.colors_and_gift.gift_to());
    let departed_kicks = departed.map_or(L::Count::ZERO, |row| row.times_kicked);
    let departed_choices = departed.map_or_else(Vec::new, |row| row.choices().collect());
    let chosen = casting::chosen_type::of_spell(s, t, from);
    let kicked = original.map_or(departed_kicks, |original| {
        casting::times_kicked(s, t, original.slot)
    });
    let repeated = original.map_or_else(Vec::new, |original| {
        casting::repeated::paid(s, t, original.slot)
    });
    let paid_counters = original.map_or_else(Vec::new, |original| {
        casting::pay_more_for_counters::paid(s, t, original.slot)
    });
    let slot = L::Slot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .ok_or(Full::here())?;
    let face = s.make_token(t, slot, controller, what)?;
    // It is put on the stack, not cast (CR 707.10): no Cast event follows.
    event::move_one(s, t, game.sink, slot, Zone::Stack, Reason::Effect)?;
    let spell = s
        .spell(s.object_ref(slot))
        .expect("a spell copy just put on the stack");
    s.become_spell(spell, face, controller);
    let (card, _) = s.definition(slot).record(t);
    copy.item = StackItem::Spell {
        object: s.object_ref(slot),
        controller,
        card,
        face,
        costs: copy.costs(),
        paid: copy.paid(),
    };
    if L::Batch::SUPPORTED {
        copy.batch = L::Batch::of(batch_count, false).expect("spell copy batch count >= 1");
    }
    // CR 700.2f: "Changing a spell or ability’s target can’t change its mode."
    // CR 700.2g: "A copy of a modal spell or ability copies the mode(s) chosen for it."
    if !modes.is_empty() {
        s.remember(slot, Memo::Modes(modes))?;
    }
    // The number of times the spell was kicked is a choice made for it (see CR 707.10).
    if !kicked.is_zero() {
        s.remember(slot, Memo::Kicked(kicked))?;
    }
    // So are the numbers of times its other costs were paid.
    casting::repeated::give(s, &repeated, slot)?;
    // So is the mana paid for more counters.
    casting::pay_more_for_counters::give(s, &paid_counters, slot)?;
    // So are the cards spliced onto it.
    if let Some(original) = original
        && casting::splice::has_spliced(s, t, original.slot)
    {
        casting::splice::copy(s, original.slot, slot)?;
    }
    // A spell that has left the stack had them, and its repeated payments, kept with it.
    for memo in departed_choices {
        s.remember(slot, memo)?;
    }
    // And the opponent promised its gift.
    if let Some(original) = original {
        casting::gift::copy(s, t, original.slot, slot)?;
    } else if let Some(opponent) = departed_gift {
        s.remember(slot, Memo::GiftTo(opponent))?;
    }
    // Its effects read the objects that paid for the original.
    if let Some(original) = original
        && t.can_either(Capability::ReadsConvokers, Capability::ReadsEmergeToughness)
    {
        s.copy_what_paid(original, s.object_ref(slot))?;
    }
    // And the creature type chosen for its targets.
    casting::chosen_type::copy(s, chosen, slot)?;
    s.put_on_stack(game.sink, copy)?;
    // See CR 707.10: "A copy of a spell or ability copies both the characteristics of the spell
    // or ability and all decisions made for it, including modes, targets, the value of X,
    // and additional or alternative costs."
    s.keep_stack_shares(shares)?;
    // See CR 707.10c: "the copy is put onto the stack with those targets."
    if t.listens_anywhere().hears(EventKind::Targeted) {
        casting::top_targeted(s, t)?;
    }
    if t.listens_anywhere().hears(EventKind::SpellCopied) {
        copied(s, t, slot, controller, batch_count)?;
    }
    Ok(slot)
}

/// Whether each of `count` copies of `original` is an entry of its own in `Large`, because an
/// ability of the game triggers on each one: on it being put onto the stack, or on its targets
/// becoming the target of a spell or ability, as ward does. Each copy may be countered apart from
/// the rest. Past [`TARGETED_BATCH_CAP`] the copies are kept together all the same: their entry then
/// triggers an ability on becoming a target once for each copy, and one on being put onto the stack
/// only once.
pub(super) fn triggers_apart<L: Layout>(
    t: &GameTable,
    original: &StackEntry<L>,
    count: u64,
) -> bool {
    count <= TARGETED_BATCH_CAP
        && (t.can(Capability::WatchesStack)
            || !original.targets.is_empty() && t.listens_anywhere().hears(EventKind::Targeted))
}

/// Raises [`Event::SpellCopied`] for the copy in `slot` that `controller` just put on the
/// stack, for the abilities that trigger on a spell copied ("whenever you cast or copy"). In
/// `Large` the copy stands for `count` alike copies, each its own event, which match once as
/// [`MatchedEvent::Copied`] with `copies` set, so each ability queues one batch of `count`
/// triggers however large `count` is. Out of line: only a game with such an ability asks.
#[cold]
#[inline(never)]
pub(super) fn copied<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    count: u64,
) -> Result<(), Full> {
    let copy = s.object_ref(slot);
    if count <= 1 {
        return crate::stack::trigger::match_event(s, t, &Event::SpellCopied { copy, controller });
    }
    let copies = L::Count::try_from_u64(count).ok_or_else(Full::here)?;
    crate::stack::trigger::match_built(
        s,
        t,
        &MatchedEvent::Copied {
            spell: copy,
            controller,
            cast: false,
            copies,
        },
    )
}
