//! Pays the parts of an ability's cost that act on its own source: tapping it, sacrificing
//! it, discarding it, exiling it, returning it to its owner's hand, putting it on the bottom of
//! its owner's library, revealing it, removing a counter from it or putting counters on it. Also
//! pays the part that acts on the permanent that granted the ability, and reveals a source in
//! hand when its ability is announced.
//!
//! Implements: none. The rules for these parts are implemented in the enclosing module.

use crate::actions::sacrifice::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::{CostAction, CostPart};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::objects::linked;
use crate::replacement::event::{self, Event, Reason, Sink};
use crate::state::{ObjectRef, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zone::Place;
use crate::zones::{counters, library};
use vellum_card::Removed;
use vellum_kernel::memos::LinkKind;

use super::super::steps::top;

/// Reveals the source before the ability is put on the stack (see CR 602.2a).
#[cold]
#[inline(never)]
pub(in crate::casting) fn reveal_activation_source<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) {
    s.reveal(sink, player, slot);
}

/// Whether doing `action` to an ability's source takes it off the battlefield, or out of another
/// zone while some mana of the game is restricted, so that the ability pays it after its mana
/// ([`super::pay`] says why): sacrificing it or putting it into a library, or exiling or returning
/// a permanent. An ability that
/// works in a graveyard or a hand exiles or discards its card there, which is no mana source,
/// before its mana. A restriction still has to judge that card as the source of the ability
/// ("activate abilities of creature sources"), and once the card has moved it is another object
/// (see [CR 400.7]): "An object that moves from one zone to another becomes a new object with no
/// memory of, or relation to, its previous existence." So there the mana is paid first, as the
/// mana abilities are activated first (see [CR 601.2g]): "the player then has a chance to
/// activate mana abilities". A mana ability that exiles its card from a hand is paid by the mana
/// solver (`mana::hand`), and these steps never see it.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
pub(super) fn removes<L: Layout>(s: &State<L>, t: &GameTable, action: CostAction) -> bool {
    let restricted = || t.can(Capability::RemembersMana);
    match action {
        CostAction::Sacrifice | CostAction::Bottom => true,
        CostAction::Exile | CostAction::ReturnToHand => {
            restricted() || top(s).object().is_some_and(|o| s.permanent(o).is_some())
        }
        CostAction::Discard => restricted(),
        CostAction::Tap
        | CostAction::Untap
        | CostAction::Reveal
        | CostAction::RevealChoice
        | CostAction::RevealChosenOpponent
        | CostAction::RemoveCounter(_)
        | CostAction::RemoveCounters(..)
        | CostAction::RemoveCountersFromOne
        | CostAction::PutCounters(..)
        | CostAction::PutXCounters(_)
        | CostAction::Choose
        | CostAction::Exert
        | CostAction::Process
        | CostAction::PutExiledWithThis
        | CostAction::ExileAny
        | CostAction::ExileFromOneGraveyard
        | CostAction::BeamUp { .. }
        | CostAction::PutOnTop
        | CostAction::Unattach => false,
    }
}

/// Pays the parts of the cost of the ability on top of the stack that take its source off the
/// battlefield, once its mana is paid ([`super::pay`] says why they wait), and then its mill
/// ([`super::mill::pay_last`]), which follows every other part.
pub(in crate::casting) fn pay_removing_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::SecretChoices) {
        reveal_choice(s, t, sink)?;
    }
    let parts = top(s)
        .ability_in(t)
        .expect("an activated ability's entry")
        .cost()
        .parts();
    for part in parts {
        if let CostPart::This(action) = *part
            && removes(s, t, action)
        {
            keep_watched_source(s, t, sink)?;
            pay_with_source(s, t, sink, action)?;
        }
    }
    super::mill::pay_last(s, t, sink)?;
    super::random_discard::pay_last(s, t, sink)
}

/// Keeps the last-known information of the permanent whose ability is being activated, which
/// a cost is about to take off the battlefield, in a game where a trigger may ask what the
/// permanent an activated ability is of was (see CR 608.2h).
pub(in crate::casting) fn keep_watched_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if !t.can(Capability::WatchesActivations) {
        return Ok(());
    }
    let Some(source) = top(s)
        .object()
        .filter(|&source| s.permanent(source).is_some())
    else {
        return Ok(());
    };
    crate::continuous::layers::refresh(s, t, sink)?;
    match s.permanent(source) {
        Some(permanent) => s.record_last_known(t, permanent),
        None => Ok(()),
    }
}

/// "Reveal the creature type you chose" or "Reveal the player you chose", if the ability on top of the stack costs that: every
/// player learns the value, and the ability keeps it as its X, which says "the chosen type" or "the chosen player" as it
/// resolves (see [CR 607.2d]): "The second ability refers only to a choice made as a result of the
/// first ability." It is paid before a sacrifice of the source, which ends what the source
/// remembers (costs may be paid in any order, see CR 601.2h), and after the mana, since a player
/// who takes back an activation while paying its mana has revealed nothing. Out of line: only a
/// game with such a cost comes here.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
pub(super) fn reveal_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let reveals = (entry.ability_in(t)).and_then(|a| a.cost().reveals_secret());
    let (player, Some(source)) = (entry.controller(), entry.object()) else {
        return Ok(());
    };
    let Some(kind) = reveals else {
        return Ok(());
    };
    let value = (s.secret_choice_of(player, source.slot, kind))
        .expect("only the player who chose activates the ability");
    sink.note(Event::ValueChosen { player, value });
    s.announce_x(L::Count::try_from_u64(value.x().into()).ok_or(Full::here())?);
    Ok(())
}

/// Does `action` to the source of the ability `entry`, as the part of its cost that says so.
#[allow(clippy::too_many_lines, reason = "one arm per action of a cost")]
pub(super) fn pay_with_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
) -> Result<(), Full> {
    let source = top(s).object().expect("an activated ability's source");
    match action {
        CostAction::Tap => match s.permanent(source) {
            Some(permanent) => event::tap_together(s, t, sink, permanent),
            None => Ok(()),
        },
        // {Q} (see CR 107.6): through the untap that every other untap takes, so what triggers
        // when a permanent becomes untapped sees it.
        CostAction::Untap => match s.permanent(source) {
            Some(permanent) => event::untap(s, t, sink, permanent),
            None => Ok(()),
        },
        // "Exert Basri" (see CR 701.43a), by the player activating the ability.
        CostAction::Exert => {
            if s.permanent(source).is_none() {
                return Ok(());
            }
            let player = top(s).controller();
            crate::combat::attack_choices::mark_exerted(s, t, source.slot, player)
        }
        CostAction::Sacrifice => {
            event::move_one(s, t, sink, source.slot, Zone::Graveyard, Reason::Sacrifice)
        }
        CostAction::Discard => {
            // A card with no owner is in a shared library or graveyard, not in a hand, so it
            // cannot be discarded.
            let Some(discarder) = s.object(source.slot).owner() else {
                return Ok(());
            };
            event::move_one_by(
                s,
                t,
                sink,
                discarder,
                source.slot,
                Zone::Graveyard,
                Reason::Discard,
            )?;
            crate::stack::trigger::discard_batch_of_one(s, t, discarder, sink.moved_by, source.slot)
        }
        CostAction::RemoveCounter(kind) => {
            let Some(kind) = kind.or_else(|| counters::any::only_kind(s, source.slot, None)) else {
                return Ok(());
            };
            let by = Some(top(s).controller());
            counters::remove_from_object(&mut Game::new(s, t, sink), source, kind, 1.into(), by)
        }
        // All of them in one removal, so "when the last is removed" triggers once. Counters of
        // any kind come here only where the source has one kind ([`super::pay`] asks
        // otherwise).
        CostAction::RemoveCounters(kind, removed) => {
            let Some(kind) = kind.or_else(|| counters::any::only_kind(s, source.slot, None)) else {
                return Ok(());
            };
            let n = match removed {
                Removed::Exactly(n) => n.into(),
                // Announced as the ability was activated, and no more than the counters there
                // ([`crate::casting::x_options`]).
                Removed::X | Removed::AnyNumber => top(s).x,
                // The effect reads how many there were, which the entry keeps as its X.
                Removed::All => {
                    let all = s.counters_of(source.slot, kind);
                    s.announce_x(all);
                    all
                }
                Removed::For(_) => unreachable!("only an effect asks for this payment"),
            };
            let by = Some(top(s).controller());
            counters::remove_from_object(&mut Game::new(s, t, sink), source, kind, n, by)
        }
        // A card in hand was already revealed at announcement (see CR 602.2a) and
        // "remains revealed from the time the spell or ability is announced until the
        // time it leaves the stack" (see CR 701.20a).
        CostAction::Reveal => {
            if s.object(source.slot).zone() != Zone::Hand {
                s.reveal(sink, top(s).controller(), source.slot);
            }
            Ok(())
        }
        // Paid by [`reveal_choice`], before the source can be sacrificed.
        CostAction::RevealChoice | CostAction::RevealChosenOpponent => Ok(()),
        // "Exile this card from your graveyard", as encore's (see CR 702.141a), "Exile this
        // artifact" of a permanent, and craft's "Exile this permanent", whose card is linked to
        // the permanent it was, as its materials are (see CR 702.167a). A mana ability that
        // sacrificed the permanent meanwhile left nothing to exile.
        CostAction::Exile => {
            if !s.is_current(source) {
                return Ok(());
            }
            let Some(owner) = s.object(source.slot).owner() else {
                return Ok(());
            };
            event::move_one_by(s, t, sink, owner, source.slot, Zone::Exile, Reason::Exile)?;
            if top(s)
                .ability_in(t)
                .is_some_and(|a| a.is_craft() || a.hands_exiled_to_tokens())
                && s.object(source.slot).zone() == Zone::Exile
            {
                // The link names the permanent as it was, so the ability's effect finds the card
                // in exile (see CR 400.7j).
                let (game, card) = (&mut Game::new(s, t, sink), Bitboard::single(source.slot));
                linked::link(game, card, source, LinkKind::ExiledWith)?;
            }
            Ok(())
        }
        // "Return this land to its owner's hand", whoever controls it (see CR 400.3). A token
        // goes there too, and then ceases to exist (see CR 111.7).
        CostAction::ReturnToHand => match s.permanent(source) {
            Some(_) => event::move_one(s, t, sink, source.slot, Zone::Hand, Reason::Effect),
            None => Ok(()),
        },
        // "Put this creature on the bottom of its owner's library", whoever controls it (see
        // CR 400.3). The ability stays on the stack.
        CostAction::Bottom => put_on_bottom(s, t, sink, source),
        // "Put a page counter on this artifact". A cost puts these counters, not an effect, so a
        // replacement of only the counters an effect puts does not apply. The cost has been paid
        // whatever one that does apply makes of them (see [CR 118.11]): "The actions performed
        // when paying a cost may be modified by effects. Even if they are, meaning the actions
        // that are performed don’t match the actions that are called for, the cost has still
        // been paid."
        //
        // [CR 118.11]: https://yawgatog.com/resources/magic-rules/#R11811
        CostAction::PutCounters(kind, n) => {
            let Some(permanent) = s.permanent(source) else {
                return Ok(());
            };
            let by = counters::Putter::other(top(s).controller());
            counters::add(&mut Game::new(s, t, sink), permanent, kind, n.into(), by)
        }
        // "Unattach this Equipment" (see CR 701.3d): it stays on the battlefield unattached.
        CostAction::Unattach => unattach(s, t, sink, source),
        // Only chosen cards in exile are put into graveyards, only chosen cards are put on top or
        // exiled from any graveyard, and only chosen creatures are beamed up or get X counters.
        CostAction::Choose
        | CostAction::PutXCounters(_)
        | CostAction::BeamUp { .. }
        | CostAction::RemoveCountersFromOne
        | CostAction::PutOnTop
        | CostAction::Process
        | CostAction::PutExiledWithThis
        | CostAction::ExileAny
        | CostAction::ExileFromOneGraveyard => {
            unreachable!("the card table refuses a cost the engine cannot pay")
        }
    }
}

/// Pays "Unattach this Equipment" with the permanent `source`, if it is still there. What it was
/// attached to loses what the Equipment gave it, the ability being activated included.
#[cold]
#[inline(never)]
pub(super) fn unattach<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
) -> Result<(), Full> {
    if let Some(permanent) = s.permanent(source) {
        note_unattached_from(s, t, permanent.slot());
        crate::stack::trigger::unattaching(s, t, permanent.slot())?;
        crate::actions::attach::unattach(s, permanent);
        crate::continuous::layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Where the ability on top of the stack asks what its cost unattached `equipment` from
/// ([`Condition::UnattachedFrom`]), answers it while the two are still attached, and keeps the
/// answer as the ability's X.
fn note_unattached_from<L: Layout>(s: &mut State<L>, t: &GameTable, equipment: L::Slot) {
    let Some(filter) = top(s)
        .ability_in(t)
        .and_then(vellum_card::Ability::unattached_from)
    else {
        return;
    };
    let player = top(s).controller();
    let words = s.words_of(equipment);
    let passes = (s.object(equipment).attached_to())
        .is_some_and(|host| filter.matches(s, t, host, player, &words));
    s.announce_x(u8::from(passes).into());
}

/// Puts the permanent `source` on the bottom of its owner's library, for the player activating its
/// ability. A mana ability that moved the permanent meanwhile left nothing to put there.
#[cold]
#[inline(never)]
fn put_on_bottom<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
) -> Result<(), Full> {
    // A permanent, or the card of an ability that works in a graveyard.
    if !s.is_current(source) {
        return Ok(());
    }
    let player = top(s).controller();
    library::put_into(&mut Game::new(s, t, sink), player, source, Place::Bottom)
}

/// Does `action` to the permanent that granted the ability on top of the stack
/// ([`CostPart::Granter`]): exiles, taps or unattaches it (see CR 701.3d), whoever controls it,
/// or sacrifices it, which is offered only to its controller (`granter_payable`). The mana payment leaves it
/// alone (`keep_granter`), so it is still there, and still untapped for a tap.
#[cold]
#[inline(never)]
pub(super) fn pay_with_granter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
) -> Result<(), Full> {
    let StackItem::Activated {
        paid: Some(granter),
        ..
    } = top(s).item
    else {
        unreachable!("an ability a permanent grants keeps that permanent");
    };
    if action == CostAction::Tap {
        return match s.permanent(granter) {
            Some(permanent) => event::tap_together(s, t, sink, permanent),
            None => Ok(()),
        };
    }
    if action == CostAction::Sacrifice {
        return match s.permanent(granter) {
            Some(permanent) => sacrifice(&mut Game::new(s, t, sink), permanent),
            None => Ok(()),
        };
    }
    if action == CostAction::Unattach {
        return unattach(s, t, sink, granter);
    }
    // "Remove all aim counters from Hankyu": the effect reads how many there were, which the entry
    // keeps as its X. None is a number too (see CR 118.5), as is what has left.
    if let CostAction::RemoveCounters(Some(kind), Removed::All) = action {
        if s.permanent(granter).is_none() {
            return Ok(());
        }
        let all = s.counters_of(granter.slot, kind);
        s.announce_x(all);
        let by = Some(top(s).controller());
        return counters::remove_from_object(&mut Game::new(s, t, sink), granter, kind, all, by);
    }
    let player = top(s).controller();
    let mut game = Game::new(s, t, sink);
    let exiled = Bitboard::single(granter.slot);
    crate::zones::move_all_by(&mut game, player, exiled, Zone::Exile, Reason::Exile)
}
