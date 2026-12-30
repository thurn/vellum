//! "One or more" triggers on what the engine does to one object at a time.
//!
//! Permanents becoming tapped ([`crate::card::TriggerEvent::BecomesTapped`] with `batched`) and
//! creatures being dealt excess noncombat damage
//! ([`crate::card::TriggerEvent::DealtExcessNoncombatDamage`]) are matched as each one is, and an
//! ability that already triggered on the event is passed over ([`match_once`]). So are players
//! who each lose exactly so much life ([`crate::card::TriggerEvent::LosesExactLife`]), and players
//! who are dealt damage together ([`crate::card::TriggerEvent::IsDealtDamage`] with `batched`), and
//! the sources that deal damage to one player together, which are one event for each player, and
//! the sources of one player that deal damage to "one or more" players, which are one event for
//! each such controller.
//!
//! Batched discard triggers ([`crate::card::TriggerEvent::Discards`] with `batched`):
//! "Whenever you discard one or more cards". Raised once per discarding player per
//! instruction, cost payment or cleanup step, after the cards have moved and the per-card
//! discard events have settled. "Whenever a spell or ability an opponent controls causes you to
//! discard cards" ([`crate::card::TriggerEvent::DiscardedByOpponent`] with `batched`) is matched
//! with them, for what caused the discard is noted on the same event.
//!
//! It also holds the opposite, an ability that triggers for each of several tokens created
//! together ([`fire_each_token`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::subject::MatchSubject;
use super::zone_batch::names_the_batch;
use super::{fire_through, fires, match_built, match_kind, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent, Recipient};
use crate::state::{AbilityRef, ObjectRef, PendingTrigger, State, TriggeredAbility};
use crate::table::GameTable;
use vellum_card::DamageTaker;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// Matches `player` discarding `cards` as one batch against the batched discard triggers of the
/// game, each card where the discard put it. `by` controls the resolving spell or ability that
/// causes the discard, and is `None` for a cost of casting or activating and for the cleanup
/// step's discard. Callers test first that a card of the game listens
/// for batched discards (`EventKind::DiscardBatch`), so a game without one pays that test alone.
#[cold]
#[inline(never)]
pub(crate) fn discard_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    by: Option<Seat>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    match_built(s, t, &MatchedEvent::DiscardBatch { player, by, cards })
}

/// [`discard_batch`] of `card`, which `player` discarded by itself. One test in a game with no card
/// that listens for batched discards.
#[inline]
pub(crate) fn discard_batch_of_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    by: Option<Seat>,
    card: L::Slot,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::DiscardBatch) {
        discard_batch(s, t, player, by, Bitboard::single(card))?;
    }
    Ok(())
}

/// The cards of `discarded`, which a player discarded together, that `subject` accepts: "one or
/// more nonland cards". Each is read where the discard put it, as a card discarded by itself is.
pub(super) fn discards_of<L: Layout>(
    subject: &MatchSubject<L>,
    discarded: Bitboard<L::Slot>,
    words: &Words,
) -> Bitboard<L::Slot> {
    discarded.filter(|card| subject.matches(subject.state.object_ref(card), || *words))
}

/// Has `pending`, an ability that triggered as `e` discarded cards together, carry those its
/// trigger is about if its effect names them: "you may exile one of them from your graveyard"
/// ([`vellum_card::Objects::TriggeredOn`]). One that has left where the discard put it is not
/// found (see [CR 400.7]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[cold]
#[inline(never)]
pub(super) fn carry_discarded<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    let &MatchedEvent::DiscardBatch { cards, .. } = e else {
        return Ok(());
    };
    let of = &pending.of;
    if !names_the_batch(super::ability(t, of)) {
        return Ok(());
    }
    let source = of.source.map(|source| source.slot);
    let words = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source,
        controller: of.controller.seat(),
    };
    let named = discards_of(&subject, cards, &words);
    pending.info = s.carry(pending.info, named)?;
    Ok(())
}

/// Matches `object`, which just became tapped, against the abilities that trigger when "one or
/// more" permanents become tapped. One tapped by itself is an event of its own, whatever else
/// the event in progress has tapped.
#[cold]
#[inline(never)]
pub(super) fn tapped_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
) -> Result<(), Full> {
    let e = MatchedEvent::TappedTogether { object };
    if s.taps_together() {
        match_once(s, t, &e)
    } else {
        match_kind(s, t, &e)
    }
}

/// Matches `player` losing `amount` life against the abilities that trigger when "one or more"
/// players each lose exactly so much, as part of the event in progress. While several sources
/// deal damage at once, what each takes is part of a total that is matched after all of it
/// ([`State::set_losses_summed`]).
#[cold]
#[inline(never)]
pub(super) fn lost_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if s.losses_summed() {
        return Ok(());
    }
    match_once(s, t, &MatchedEvent::LifeLostExactly { player, amount })
}

/// Matches the permanent `object`, just dealt `amount` excess damage, `combat` damage or not,
/// against the abilities that trigger when "one or more" creatures (batched, once per damage
/// event) or "a creature" (unbatched, once per creature) is dealt excess damage.
#[cold]
#[inline(never)]
pub(crate) fn dealt_excess<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    amount: L::Count,
    combat: bool,
) -> Result<(), Full> {
    let e = MatchedEvent::ExcessDamage {
        object,
        amount,
        combat,
    };
    let mut visited = Vec::new();
    visit_kind(s, t, e.kind(), &mut |s, trigger, of, words| {
        if trigger.batched {
            fire_once(s, t, trigger, of, &e, words, &mut visited)
        } else {
            fire_through(s, t, trigger, of, &e, words)
        }
    })
}

/// Matches the `amount` that one effect prevented of the damage dealt to `player` at one time
/// against the abilities that trigger on it ([`crate::card::TriggerEvent::DamagePreventedTo`]).
#[cold]
#[inline(never)]
pub(crate) fn damage_prevented<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    super::match_kind(s, t, &MatchedEvent::DamagePrevented { player, amount })
}

/// Matches `e`, a part of the event in progress, against the abilities that listen to it and have
/// not triggered on that event yet ([`fire_once`]).
fn match_once<L: Layout>(s: &mut State<L>, t: &GameTable, e: &MatchedEvent<L>) -> Result<(), Full> {
    let mut visited = Vec::new();
    visit_kind(s, t, e.kind(), &mut |s, trigger, of, words| {
        fire_once(s, t, trigger, of, e, words, &mut visited)
    })
}

/// Has the ability `of` trigger on `e`, a part of the event in progress, unless it has triggered on
/// that event already, and notes that it did (see [CR 603.2c]): "An ability triggers only once each
/// time its trigger event occurs."
///
/// `visited` holds the abilities already offered `e`. Two abilities that nothing tells apart, such
/// as those of two like emblems, are counted: the second of them is passed over once two of them
/// have triggered.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn fire_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
    visited: &mut Vec<AbilityRef<L, TriggeredAbility>>,
) -> Result<(), Full> {
    visited.push(of);
    let alike = visited.iter().filter(|&seen| *seen == of).count();
    let player = players_part(s, trigger, e);
    let fired = s.fired_together(&of, player);
    if fired >= alike {
        return if trigger.names_damaged_players() {
            damaged_too(s, t, trigger, of, e, words, fired)
        } else {
            Ok(())
        };
    }
    if fires(s, t, trigger, &mut of.clone(), e, words)?.is_none() {
        return Ok(());
    }
    s.note_fired_together(of, player)?;
    fire_through(s, t, trigger, of, e, words)
}

/// Has `pending`, an ability that triggers once for "one or more" players dealt damage, carry the
/// player whom `e` damages if its effect names them ([`vellum_card::Players::DamagedOpponents`]).
#[cold]
#[inline(never)]
pub(super) fn carry_damaged<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::DealtDamage {
        to: Recipient::Player(player),
        ..
    } = e
        && ability.names_damaged_opponents()
    {
        pending.info = s.carry_damaged_player(pending.info, player)?;
    }
    Ok(())
}

/// Has the ability `of`, which triggered `fired` times on an earlier part of the event in progress,
/// name the player whom `e` damages too, if its trigger is about that damage and its effect names
/// those players ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
fn damaged_too<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
    fired: usize,
) -> Result<(), Full> {
    let &MatchedEvent::DealtDamage {
        to: Recipient::Player(player),
        ..
    } = e
    else {
        return Ok(());
    };
    if !super::ability(t, &of).names_damaged_opponents() {
        return Ok(());
    }
    if let Some(info) = fires(s, t, trigger, &mut of, e, words)? {
        s.add_to_damaged_players(of, info.player(), fired, player)?;
    }
    Ok(())
}

/// The part of the event that `e` belongs to, for an ability that triggers once for each part: the
/// player dealt damage, where it triggers for each player dealt damage by "one or more" sources
/// ([`Trigger::deals_damage_to`] with `batched`), or the controller of the source, where it
/// triggers for each player whose sources damage "one or more" players
/// ([`Trigger::sources_damage_players`]). `None` for an ability that triggers once for the whole
/// event.
fn players_part<L: Layout>(s: &State<L>, trigger: &Trigger, e: &MatchedEvent<L>) -> Option<Seat> {
    match (trigger.event, e) {
        (
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayersByController,
                ..
            },
            &MatchedEvent::DealtDamage { source, .. },
        ) => Some(crate::combat::damage::source_controller(s, source)),
        (
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerBySource,
                ..
            },
            &MatchedEvent::DealtDamage {
                to: Recipient::Player(player),
                ..
            },
        ) => Some(player),
        _ => None,
    }
}

/// Matches each of the `tokens` that `controller` created together by itself, for an ability that
/// triggers "whenever you create a token" (see [CR 603.2c]): "However, it can trigger repeatedly
/// if one event contains multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn fire_each_token<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (controller, tokens): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    for index in 0..s.battlefield().len() {
        let slot = s.battlefield()[index];
        if tokens.contains(slot) {
            let one = MatchedEvent::Tokens {
                controller,
                tokens: Bitboard::single(slot),
            };
            super::fire_granted(s, t, trigger, of, &one, words, granter)?;
        }
    }
    Ok(())
}

/// `batch` once for each of the `each` tokens of the stack created, or `None` when that is no
/// time at all.
#[cold]
#[inline(never)]
pub(super) fn for_each_token<L: Layout>(
    s: &State<L>,
    source: Option<ObjectRef<L>>,
    batch: L::Batch,
    each: u64,
) -> Option<L::Batch> {
    let stacked = (source.filter(|&r| s.is_current(r))).is_some_and(|r| s.multiplicity(r.slot) > 1);
    L::Batch::of(batch.count().saturating_mul(each), stacked)
}

/// The share of `amount` that each token of a stack has in the event, which triggers once for
/// each of them: of the damage that they deal, or of the life that they gain ("that much").
/// `None` when the event is not one of a stack, or is all the damage dealt to one recipient, which
/// `trigger` counts once.
#[inline]
pub(super) fn token_share<L: Layout>(
    trigger: &Trigger,
    e: &MatchedEvent<L>,
    amount: L::Count,
) -> Option<L::Count> {
    let dealt = if let MatchedEvent::Damage {
        amount, dealers, ..
    } = *e
    {
        Some((amount, dealers))
    } else if let MatchedEvent::DealtDamage {
        amount, dealers, ..
    } = *e
        && !trigger.batched
        && super::damage::counts_each_source(trigger)
    {
        Some((amount, dealers))
    } else {
        None
    };
    if let Some((amount, dealers)) = dealt {
        return (dealers.tokens() > 1)
            .then(|| dealers.each(amount.to_u64()))
            .and_then(L::Count::try_from_u64);
    }
    if let MatchedEvent::LifeGained { events, .. } = *e
        && events.to_u64() > 1
    {
        return L::Count::try_from_u64(amount.to_u64() / events.to_u64());
    }
    None
}
