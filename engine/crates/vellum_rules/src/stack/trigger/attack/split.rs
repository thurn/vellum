//! Splits a declaration of attackers before it is matched: one attacker at a time, or the
//! attackers of each player and planeswalker on their own.

use super::carry_attackers;
use vellum_card::Declared;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Subject;
use crate::card::Trigger;
use crate::card::TriggerEvent;
use crate::card::Words;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::AbilityRef;
use crate::state::AttackTarget;
use crate::state::ObjectRef;
use crate::state::PendingTrigger;
use crate::state::State;
use crate::state::TriggeredAbility;
use crate::table::GameTable;

/// Whether `trigger` is "whenever a creature you control attacks": about any attacker that a
/// filter accepts, so that a declaration of several is several occurrences of its event.
#[inline]
pub(in crate::stack::trigger) fn each_attacker(trigger: &Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::Attacks | TriggerEvent::AttacksBattle
    ) && match &trigger.subject {
        Subject::A(filter) => !filter.at_most_one_each(),
        Subject::Another(_) => true,
        // "This creature or another creature you control", but not "this creature or enchanted
        // creature", of which only one can attack.
        Subject::ThisOr(_) => !trigger.subject.is_this_or_host(),
        Subject::This
        | Subject::AttachedTo
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Carried(_) => false,
    }
}

/// Matches a declaration of several attackers against a trigger about each of them
/// ([`each_attacker`]), one attacker at a time ([CR 603.2c]): "An ability triggers only once
/// each time its trigger event occurs. However, it can trigger repeatedly if one event contains
/// multiple occurrences." The attackers are taken in battlefield order, so the triggers wait
/// in the same order every run.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(in crate::stack::trigger) fn fire_each<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    for index in 0..s.battlefield().len() {
        let attacker = s.battlefield()[index];
        if attackers.contains(attacker) {
            let one = MatchedEvent::Attack {
                player,
                attackers: Bitboard::single(attacker),
            };
            crate::stack::trigger::fire_granted(s, t, trigger, of, &one, words, granter)?;
        }
    }
    Ok(())
}

/// Matches a declaration of attackers against a trigger that counts them separately for each
/// player attacked ([`Declared::per_player`]), and for each planeswalker attacked if it says so
/// ([`Declared::per_planeswalker`]), or for each planeswalker alone ([CR 508.3e]): "triggers if one or more creatures the first
/// player controls are declared as attackers attacking the second player." The players come in seat
/// order and the planeswalkers in battlefield order, so the triggers wait in the same order every
/// run.
///
/// [CR 508.3e]: https://yawgatog.com/resources/magic-rules/#R5083e
#[cold]
#[inline(never)]
pub(in crate::stack::trigger) fn fire_each_defender<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, declared): (&Trigger, Declared),
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
) -> Result<(), Full> {
    each_group(s, declared, &of.clone(), attackers, &mut |s, group| {
        fire_group(s, t, trigger, of, (player, group), words)
    })
}

/// What is done with each group of attackers ([`each_group`]).
type VisitGroup<'a, L> =
    &'a mut dyn FnMut(&mut State<L>, Bitboard<<L as Layout>::Slot>) -> Result<(), Full>;

/// Calls `visit` with the attackers of each player, and of each planeswalker, that `declared`
/// counts apart for the ability `of`. A group may be empty.
fn each_group<L: Layout>(
    s: &mut State<L>,
    declared: Declared,
    of: &AbilityRef<L, TriggeredAbility>,
    attackers: Bitboard<L::Slot>,
    visit: VisitGroup<'_, L>,
) -> Result<(), Full> {
    let players = if declared.is_at_an_opponent() {
        s.opponents_of(of.controller.seat())
    } else if declared.is_at_enchanted_player() {
        // "Whenever enchanted player is attacked": the player the Aura is attached to now (see
        // CR 303.4b).
        (of.source
            .and_then(|aura| s.object(aura.slot).enchanted_player()))
        .map_or(PlayerSet::NOBODY, PlayerSet::only)
    } else if declared.per_player() {
        s.players()
    } else {
        PlayerSet::NOBODY
    };
    for defender in players.in_seat_order() {
        let group = attackers.filter(|slot| match s.object(slot).attack_target() {
            Some(AttackTarget::Player(attacked)) => attacked == defender,
            Some(AttackTarget::Planeswalker(walker)) => {
                declared.is_with_planeswalkers() && s.controller(walker) == defender
            }
            Some(
                AttackTarget::Battle(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_),
            )
            | None => false,
        });
        visit(s, group)?;
    }
    if !declared.per_planeswalker() {
        return Ok(());
    }
    for index in 0..s.battlefield().len() {
        let walker = s.battlefield()[index];
        let group = attackers.filter(|slot| {
            matches!(s.object(slot).attack_target(),
                Some(AttackTarget::Planeswalker(attacked)) if attacked == walker)
        });
        visit(s, group)?;
    }
    Ok(())
}

/// The triggers that a declaration of attackers makes of `of`, a delayed ability whose trigger
/// counts the attackers of each defender apart: "until your next turn, whenever one or more
/// creatures attack one of your opponents, those creatures get +2/+2". One for each group that
/// its trigger accepts, carrying the creatures of that group if its effect names them, in the
/// order [`fire_each_defender`] takes them.
#[cold]
#[inline(never)]
pub(in crate::stack::trigger) fn delayed_groups<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, declared): (&Trigger, Declared),
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
) -> Result<Vec<PendingTrigger<L>>, Full> {
    let mut made = Vec::new();
    each_group(s, declared, &of.clone(), attackers, &mut |s, group| {
        let attack = MatchedEvent::Attack {
            player,
            attackers: group,
        };
        let mut of = of;
        if group.is_empty() {
            return Ok(());
        }
        if let Some(info) = crate::stack::trigger::fires(s, t, trigger, &mut of, &attack, None)? {
            let mut pending = PendingTrigger {
                of,
                info,
                words: None,
                batch: Default::default(),
            };
            carry_attackers(s, t, (trigger, declared), &mut pending, &attack, None)?;
            made.push(pending);
        }
        Ok(())
    })?;
    Ok(made)
}

/// Matches `group`, the attackers of one player or planeswalker, if there are any.
fn fire_group<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (player, group): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
) -> Result<(), Full> {
    if group.is_empty() {
        return Ok(());
    }
    let attack = MatchedEvent::Attack {
        player,
        attackers: group,
    };
    crate::stack::trigger::fire_through(s, t, trigger, of, &attack, words)
}
