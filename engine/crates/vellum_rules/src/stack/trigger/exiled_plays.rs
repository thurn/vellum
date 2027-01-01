//! The abilities that trigger when a card exiled with their source is played
//! ([`TriggerEvent::PlaysExiledWithThis`](vellum_card::TriggerEvent::PlaysExiledWithThis)), and
//! those that trigger when one is played under a permission of their source, wherever it was played
//! from ([`TriggerEvent::PlaysThisWay`](vellum_card::TriggerEvent::PlaysThisWay)). It also tells the
//! delayed abilities about cards played "this way" which cards were played in another way.
//!
//! Implements: CR 603.11
//!
//! It queues the abilities linked to the card as it is played (see CR 607.2a).

use super::subject::MatchSubject;
use super::{enqueue, visit_kind};
use crate::card::TriggerEvent;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::replacement::event::EventKind;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Whether an ability of the game triggers as a card is played.
#[inline]
pub(crate) fn hears_plays(t: &GameTable) -> bool {
    t.listens_any().hears(EventKind::Played)
}

/// Queues the abilities that trigger because `player` is playing the card in `slot`, which is
/// still where it is played from. It is asked then because a card forgets what exiled it as it
/// leaves exile (see CR 400.7), and the queued ability waits until a player would receive
/// priority, by which time the spell has been cast or the land is on the battlefield.
#[inline]
pub(crate) fn played_exiled_with<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    if !hears_plays(t) || s.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    queue(s, t, player, slot)
}

#[cold]
#[inline(never)]
fn queue<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let Some(source) = s.memos(slot).exiled_with() else {
        return Ok(());
    };
    let card = s.object_ref(slot);
    let event = TriggerEvent::PlaysExiledWithThis;
    let info = TriggerInfo::new(None, player, L::Count::ZERO);
    queue_of(s, t, event, (player, source), card, info)
}

/// Queues the abilities of `event` that the permanent in `source` has and whose subject accepts
/// `card`, which `player` is playing. Each is about what `info` says.
fn queue_of<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    event: TriggerEvent,
    (player, source): (Seat, L::Slot),
    card: ObjectRef<L>,
    info: TriggerInfo<L>,
) -> Result<(), Full> {
    visit_kind(s, t, EventKind::Played, &mut |s, trigger, of, words| {
        let controller = of.controller.seat();
        if trigger.event != event
            || of.source.map(|r| r.slot) != Some(source)
            || !s.is_for(&trigger.whose, player, controller)
        {
            return Ok(());
        }
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source: Some(source),
            controller,
        };
        if !subject.matches(card, || words.unwrap_or_else(|| s.words_of(source))) {
            return Ok(());
        }
        enqueue(
            s,
            t,
            PendingTrigger {
                of,
                info,
                words: None,
                batch: Default::default(),
            },
        )
    })
}

/// Queues the abilities of the permanent `maker` that trigger because `player` plays `card` under
/// its permission ([CR 603.11]): "Some objects have a static ability that’s linked to one or more
/// triggered abilities." `card` is the spell already on the stack, which the ability is about, or a
/// land card still in exile, which it can't name since the land is a new object. The queued ability
/// waits until a player would receive priority.
///
/// [CR 603.11]: https://yawgatog.com/resources/magic-rules/#R60311
#[cold]
#[inline(never)]
pub(crate) fn played_this_way<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    maker: L::Slot,
    card: ObjectRef<L>,
) -> Result<(), Full> {
    if !hears_plays(t) {
        return Ok(());
    }
    let spell = (s.object(card.slot).zone() == Zone::Stack).then_some(card);
    let info = TriggerInfo::new(spell, player, L::Count::ZERO);
    queue_of(
        s,
        t,
        TriggerEvent::PlaysThisWay,
        (player, maker),
        card,
        info,
    )
}

/// Has the delayed abilities that wait for the card in `slot` to be played "this way"
/// ([`vellum_card::Trigger::is_of_play_this_way`]) stop waiting for it, as it is played from exile
/// under a permission that another card than theirs gave. `granter` is the card whose spell or
/// ability gave the permission used, or `None` if the card's own text or a static ability did. The
/// effect finds only the object that its own permission made of the card (see CR 400.7i for a land,
/// and see [CR 400.7h]): "other parts of that effect can find the new object that card becomes
/// after it moves to the stack as a result of being cast this way." The card is a new object from
/// now on, so none of them could wait for it again. It is asked while the card is still in exile,
/// where the permissions are about it. One test in a game with no ability that triggers as a card
/// is played.
///
/// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
#[inline]
pub(crate) fn played_under<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    granter: impl FnOnce(&State<L>) -> Option<L::Card>,
) {
    if t.listens_anywhere().hears(EventKind::Played)
        && !s.delayed().is_empty()
        && s.object(slot).zone() == Zone::Exile
    {
        let granter = granter(s);
        forget_played_otherwise(s, t, slot, granter);
    }
}

#[cold]
#[inline(never)]
fn forget_played_otherwise<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    granter: Option<L::Card>,
) {
    let card = s.object_ref(slot);
    let mut i = 0;
    while let Some(waiting) = s.delayed().get(i) {
        let of_another_permission = granter != Some(waiting.of.card)
            && (super::ability(t, &waiting.of).trigger())
                .is_some_and(vellum_card::Trigger::is_of_play_this_way);
        if !(of_another_permission && s.stop_waiting_for(i, card)) {
            i += 1;
        }
    }
}

/// Whether the permanent `maker` has an ability that triggers when a card is played under its
/// permission ([`played_this_way`]).
#[cold]
#[inline(never)]
pub(crate) fn triggers_this_way<L: crate::layout::Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
) -> bool {
    let (card, face) = s.definition(maker).record(t);
    t.listeners(card, face, EventKind::Played)
        .any(|l| l.trigger.event == TriggerEvent::PlaysThisWay && s.has_ability(maker, l.ability))
}

/// Drops the queued abilities of permanents that left while the spell cast under their permission was
/// being paid for. The spell becomes cast only now (see [CR 601.2i]): "Any abilities that trigger when a
/// spell is cast or put onto the stack trigger at this time." One test in a game with no such
/// ability.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[inline]
pub(crate) fn forget_departed_permitters<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
) {
    if hears_plays(t) {
        forget_departed(s, t);
    }
}

#[cold]
#[inline(never)]
fn forget_departed<L: crate::layout::Layout>(s: &mut State<L>, t: &GameTable) {
    let departed = |s: &State<L>, pending: &PendingTrigger<L>| {
        pending
            .of
            .source
            .is_some_and(|source| !s.is_current(source))
            && (super::ability(t, &pending.of).trigger())
                .is_some_and(|trigger| trigger.event == TriggerEvent::PlaysThisWay)
    };
    let gone: Vec<PendingTrigger<L>> = (s.triggers().iter())
        .filter(|pending| departed(s, pending))
        .copied()
        .collect();
    for pending in gone {
        s.discard_triggers_like(&pending);
    }
}
