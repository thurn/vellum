//! Choices made as a creature attacks: exert ([CR 701.43]) and enlist ([CR 702.154]).
//!
//! The rule is [CR 701.43d]: "“You may exert [this creature] as it attacks” is an optional
//! cost to attack (see rule 508.1g). Some objects with this static ability have a triggered
//! ability that triggers “when you do” printed in the same paragraph. These abilities are
//! linked." Once the attackers are declared and tapped, the active player is asked of each
//! attacker with an exert ability, in battlefield order, whether to exert it ([`ask`],
//! [`answer`]). Only declared attackers are asked, so a creature put onto the battlefield
//! attacking is never exerted. An exerted creature carries [`ObjectMarks::EXERTED`] with the
//! seat of the player who exerted it, and its linked ability triggers at once. The untap step
//! of that player clears the mark and keeps the creature tapped if that player controls it
//! then ([`skip_exerted_untaps`]).
//!
//! After exert, each declared attacker with enlist ([CR 702.154a]) asks the active player to
//! tap up to one eligible untapped nonattacking creature they control ([`enlist_decision`],
//! [`enlist_answer`]), when at least one eligible creature exists. Tapping one enqueues the
//! reflexive trigger carrying the tapped creature so its power is read on resolution.
//!
//! A permanent can be exerted as a cost of its own ability too, as Basri, Tomorrow's Champion's
//! "{W}, {T}, Exert Basri" does ([`mark_exerted`]), which asks nothing as it attacks.
//!
//! The questions here are reached only in a game with [`Capability::AttackChoices`], and the
//! skipped untap in one with [`Capability::SkipsUntap`], which either way to exert sets. All are
//! out of line.
//!
//! Implements: CR 701.43, CR 702.154
//!
//! [CR 701.43]: https://yawgatog.com/resources/magic-rules/#R70143
//! [CR 701.43d]: https://yawgatog.com/resources/magic-rules/#R70143d
//! [CR 702.154]: https://yawgatog.com/resources/magic-rules/#R702154
//! [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a

use vellum_card::{
    Ability, AbilityIx, Act, FaceAbility, Keywords, Limit, ObjectAbility, Prompt, Purpose, Types,
};
use vellum_kernel::memos::AbilityKey;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, Seat};

use super::attack_cost::{self, attacking};
use super::attack_parts;
use super::damage::ASKED_APART;
use super::shared_attack::{of_player, payer_of};
use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, EventKind, Sink};
use crate::stack::trigger;
use crate::state::{
    AbilityRef, ObjectMarks, Pending, PendingTrigger, State, TriggerInfo, TriggeredAbility,
};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::apart;

/// Opens the question of exerting the first declared attacker with an exert ability, if one
/// has it ([CR 508.1g]): "If there are any optional costs to attack with the chosen creatures
/// (expressed as costs a player may pay “as” a creature attacks), the active player chooses
/// which, if any, they will pay." Called once the attackers have tapped, before any cost to
/// attack is totalled (see CR 508.1h). Returns whether it opened one.
///
/// [CR 508.1g]: https://yawgatog.com/resources/magic-rules/#R5081g
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    debug_assert!(t.can(Capability::AttackChoices));
    if s.has_stacks() {
        ask_apart(s, t, sink)?;
    }
    if let Some(attacker) = next(s, t, None) {
        s.ask(Pending::Exert { attacker });
        return Ok(true);
    }
    if let Some((attacker, seen)) = next_enlist(s, t, None, 0) {
        s.ask(Pending::Enlist { attacker, seen });
        return Ok(true);
    }
    Ok(false)
}

/// Takes the attackers with an exert or an enlist ability off their stacks, so that the player is
/// asked about each of them. Of a stack too large for that ([`ASKED_APART`]), the tokens left
/// are asked about as one attacker, and again after each time that one of them pays.
#[cold]
#[inline(never)]
fn ask_apart<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    let asked = attacking(s).filter(|slot| {
        exert_ability(s, t, slot).is_some() || enlist_ability(s, t, slot, 0).is_some()
    });
    apart(s, sink, asked, ASKED_APART)?;
    Ok(())
}

/// Puts all but one token of the stack in `attacker` in a slot of their own, so that the one that stays
/// pays the cost it was asked about. The others come later in battlefield order, so they are asked
/// about next.
fn leave_the_rest<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    attacker: L::Slot,
) -> Result<(), Full> {
    let tokens = s.multiplicity(attacker);
    if L::Multiplicity::SUPPORTED && tokens > 1 {
        s.split_token_stack(sink, attacker, tokens - 1)?;
    }
    Ok(())
}

/// The question after that of exerting `attacker`, if one is left: the next attacker's.
#[cold]
#[inline(never)]
pub(super) fn after_exert<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
) -> Option<Pending<L>> {
    match next(s, t, Some(attacker)) {
        Some(attacker) => Some(Pending::Exert { attacker }),
        None => {
            next_enlist(s, t, None, 0).map(|(attacker, seen)| Pending::Enlist { attacker, seen })
        }
    }
}

/// The enlist question after the `seen`-th of `attacker`, if one is left: that attacker's next,
/// or the next attacker's.
#[cold]
#[inline(never)]
pub(super) fn after_enlist<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    seen: u8,
) -> Option<Pending<L>> {
    next_enlist(s, t, Some(attacker), seen.saturating_add(1))
        .map(|(attacker, seen)| Pending::Enlist { attacker, seen })
}

/// The question of [`Pending::Exert`]: whether the active player exerts `attacker`.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(s: &State<L>, attacker: L::Slot) -> Result<Decision<L>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    Ok(Decision::options(
        payer_of(s, attacker),
        DecisionKind::YesNo,
        options,
        Prompt::new(Purpose::Exert),
    )
    .about(Bitboard::single(attacker)))
}

/// Answers the question of [`Pending::Exert`] about `attacker`: `yes` exerts it ([`exert`]).
/// Then the next attacker with an exert ability is asked, or, once none is left, any cost to
/// attack is paid and the attack is announced, as the declaration goes on without a choice.
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
    yes: bool,
) -> Result<(), Full> {
    s.settle_question();
    sink.together();
    let done = answer_in_group(s, t, sink, attacker, yes);
    sink.apart();
    done
}

/// [`answer`], inside the group it opens.
fn answer_in_group<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
    yes: bool,
) -> Result<(), Full> {
    if yes {
        leave_the_rest(s, sink, attacker)?;
        exert(s, t, attacker)?;
    }
    if let Some(question) = after_exert(s, t, attacker) {
        s.ask(question);
        return Ok(());
    }
    super::finish::pay_then_announce(s, t, sink)
}

/// Marks the permanent in `slot` as exerted by `player` ([CR 701.43a]): "To exert a permanent,
/// you choose to have it not untap during your next untap step." It may be untapped
/// ([CR 701.43b]): "A permanent can be exerted even if it’s not tapped or has already been
/// exerted in a turn. If you exert a permanent more than once before your next untap step, each
/// effect causing it not to untap expires during the same untap step." So a player who exerts it
/// again changes nothing, and another player's exertion lasts until that player's own untap step
/// ([`State::exert`]). A creature exerted is an act that "whenever you exert a creature"
/// triggers on ([`Act::Exerts`]), however it was exerted.
///
/// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
/// [CR 701.43b]: https://yawgatog.com/resources/magic-rules/#R70143b
#[cold]
#[inline(never)]
pub(crate) fn mark_exerted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    s.exert(slot, player)?;
    if t.can(Capability::AbilityUsedThisTurn) {
        use_up_exert(s, t, slot)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted)
        && s.derived(slot).types.intersects(Types::CREATURE)
    {
        let exerted = s.object_ref(slot);
        crate::stack::trigger::permanent_acted(s, t, player, Act::Exerts, exerted)?;
    }
    Ok(())
}

/// Uses up, for the turn, each ability of the permanent in `slot` that offers to exert it only "if
/// this creature hasn't been exerted this turn"
/// ([`vellum_card::Ability::if_not_exerted_this_turn`]), however it was exerted. The mark of the
/// exert can't say this, because it lasts until an untap step, which may be skipped.
fn use_up_exert<L: Layout>(s: &mut State<L>, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
    while let Some(key) = (s.abilities(t, slot))
        .filter(|(_, ability)| once_each_turn(ability))
        .map(|(at, _)| AbilityKey::of(at))
        .find(|&key| !s.ability_used_this_turn(slot, key))
    {
        s.mark_ability_used(slot, key)?;
    }
    Ok(())
}

/// Whether `ability` offers to exert its permanent only if it hasn't been exerted this turn.
fn once_each_turn(ability: &Ability) -> bool {
    ability.is_exert() && ability.limit() == Limit::OnceEachTurn
}

/// Exerts the attacker in `attacker` (see CR 701.43d) for the player who controls it
/// ([`mark_exerted`]). Its linked "when you do" ability triggers and
/// waits, with the other triggered abilities, until a player would receive priority, so it
/// resolves before blockers are declared (see CR 603.12). One with no legal target is then
/// removed (see CR 603.3d).
fn exert<L: Layout>(s: &mut State<L>, t: &GameTable, attacker: L::Slot) -> Result<(), Full> {
    let player = s.controller(attacker);
    // Found before the exert, which uses up an ability offered only to one not yet exerted.
    let offered = exert_ability(s, t, attacker);
    mark_exerted(s, t, attacker, player)?;
    let Some((at, ability, linked)) = offered else {
        return Ok(());
    };
    // The exert ability did what it says: the permanent was exerted.
    crate::coverage::hit(ability);
    let (ObjectAbility::Own(_), Some(linked)) = (at, linked) else {
        return Ok(());
    };
    let (card, face) = s.definition(attacker).record(t);
    let object = s.object_ref(attacker);
    let pending = PendingTrigger {
        of: AbilityRef {
            source: Some(object),
            card,
            face,
            ability: TriggeredAbility::own(linked),
            controller: player.into(),
        },
        info: TriggerInfo::new(Some(object), player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)
}

/// The next declared attacker after `after` in battlefield order, or the first with `None`,
/// whose abilities now include an exert ability.
fn next<L: Layout>(s: &State<L>, t: &GameTable, after: Option<L::Slot>) -> Option<L::Slot> {
    let attackers = attacking(s);
    let mut past = after.is_none();
    for &slot in s.battlefield() {
        if !past {
            past = Some(slot) == after;
            continue;
        }
        if attackers.contains(slot) && exert_ability(s, t, slot).is_some() {
            return Some(slot);
        }
    }
    None
}

/// The exert ability of the permanent in `slot`, where among its abilities it is, and its
/// linked ability, if it has one ([`vellum_card::Ability::exert`]).
fn exert_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(ObjectAbility, &'static Ability, Option<AbilityIx>)> {
    (s.abilities(t, slot))
        .filter(|&(at, ability)| {
            !once_each_turn(ability) || !s.ability_used_this_turn(slot, AbilityKey::of(at))
        })
        .find_map(|(at, ability)| Some((at, ability, ability.exert_linked()?)))
}

/// The question of [`Pending::Enlist`]: which eligible creature to tap for `attacker`'s
/// enlist cost, or none ([CR 702.154a]): "As this creature attacks, you may tap up to one
/// untapped creature you control that you didn’t choose to attack with and that either has
/// haste or has been under your control continuously since this turn began."
///
/// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
#[cold]
#[inline(never)]
pub(crate) fn enlist_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
) -> Result<Decision<L>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let player = s.controller(attacker);
    let attackers = attacking(s);
    for &slot in s.battlefield() {
        if can_enlist(s, player, attackers, slot) && leaves_attack_payable(s, t, attackers, slot) {
            options.push(Opt::Object(slot))?;
        }
    }
    options.push(Opt::Done)?;
    Ok(Decision::options(
        player,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Enlist),
    )
    .about(Bitboard::single(attacker)))
}

/// Answers the question of [`Pending::Enlist`] about `attacker`: tapping `chosen` pays the
/// enlist cost and triggers enlist's reflexive "+X/+0" ability; `None` declines. Then the
/// next enlist ability is asked, or attack costs are paid and the attack is announced.
#[cold]
#[inline(never)]
pub(crate) fn enlist_answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
    seen: u8,
    chosen: Option<L::Slot>,
) -> Result<(), Full> {
    s.settle_question();
    sink.together();
    let done = enlist_answer_in_group(s, t, sink, attacker, seen, chosen);
    sink.apart();
    done
}

/// [`enlist_answer`], inside the group it opens.
fn enlist_answer_in_group<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
    seen: u8,
    chosen: Option<L::Slot>,
) -> Result<(), Full> {
    if let Some(enlisted) = chosen {
        leave_the_rest(s, sink, attacker)?;
        enlist(s, t, sink, attacker, seen, enlisted)?;
    }
    if let Some(question) = after_enlist(s, t, attacker, seen) {
        s.ask(question);
        return Ok(());
    }
    super::finish::pay_then_announce(s, t, sink)
}

/// Pays `attacker`'s `seen`-th enlist cost by tapping `enlisted` and enqueuing the reflexive
/// trigger carrying `enlisted` ([CR 702.154a]): "When you do, this creature gets +X/+0 until
/// end of turn, where X is the tapped creature’s power." Then abilities trigger on the creature
/// having enlisted another ([`trigger::enlisted`]).
///
/// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
fn enlist<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
    seen: u8,
    enlisted: L::Slot,
) -> Result<(), Full> {
    if let Some(permanent) = s.permanent_at(enlisted) {
        event::tap_together(s, t, sink, permanent)?;
    }
    let Some((at, ability)) = enlist_ability(s, t, attacker, seen) else {
        return Ok(());
    };
    crate::coverage::hit(ability);
    let source = s.object_ref(attacker);
    if t.can(Capability::EnlistedThisCombat) {
        s.note_enlisted(source)?;
    }
    let (card, face, triggered) = match at {
        ObjectAbility::Own(ix) => {
            let (card, face) = s.definition(attacker).record(t);
            (card, face, TriggeredAbility::own(ix))
        }
        ObjectAbility::Granted(k) => {
            let Some((_, row)) = s.granted_row(attacker, k) else {
                return Ok(());
            };
            let (face, grant) = row.grant_ref().printed(t);
            (
                row.card,
                face,
                TriggeredAbility::of(FaceAbility::Grant(grant)),
            )
        }
        ObjectAbility::Merged(..) => {
            let Some((card, face, ix, _)) = s.merged_ability(t, attacker, at) else {
                return Ok(());
            };
            (card, face, TriggeredAbility::own(ix))
        }
        ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
            return Ok(());
        }
    };
    let enlisted_ref = s.object_ref(enlisted);
    let player = s.controller(attacker);
    let pending = PendingTrigger {
        of: AbilityRef {
            source: Some(source),
            card,
            face,
            ability: triggered,
            controller: player.into(),
        },
        info: TriggerInfo::new(Some(enlisted_ref), player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)?;
    if t.listens_anywhere().hears(EventKind::Acted) {
        trigger::enlisted(s, t, player, source, enlisted_ref)?;
    }
    Ok(())
}

/// Whether `slot` can be tapped to pay an enlist cost for `player` ([CR 702.154a] and
/// [CR 702.154c]): untapped creature controlled by `player`, not declared as an attacker
/// (which also excludes the attacking creature itself), and either has haste or has been
/// controlled continuously since this turn began.
///
/// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
/// [CR 702.154c]: https://yawgatog.com/resources/magic-rules/#R702154c
fn can_enlist<L: Layout>(
    s: &State<L>,
    player: Seat,
    attackers: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    if attackers.contains(slot) || s.controller(slot) != player {
        return false;
    }
    let derived = s.derived(slot);
    if !derived.types.contains(Types::CREATURE) {
        return false;
    }
    let o = s.object(slot);
    !o.is_tapped() && (!o.is_summoning_sick() || derived.keywords.contains(Keywords::HASTE))
}

/// Whether the cost to attack can still be paid once `slot` is tapped for enlist. Optional costs
/// are chosen before the total cost is paid (see [CR 508.1g]), and "Partial payments are not
/// allowed" (see CR 508.1j), so a creature whose mana the cost needs, or that the cost itself
/// has to tap, can't be enlisted.
///
/// [CR 508.1g]: https://yawgatog.com/resources/magic-rules/#R5081g
fn leaves_attack_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    if !attack_cost::possible(t) {
        return true;
    }
    let mut enlisted = Bitboard::EMPTY;
    enlisted.insert(slot);
    let player = payer_of(s, slot);
    let attackers = of_player(s, attackers, player);
    attack_parts::leaves_mana(s, t, player, attackers, &|tapped| {
        Ok(!tapped.contains(slot)
            && attack_cost::pays_without(s, t, player, attackers, tapped | enlisted)?)
    })
    // A total too large for this layout is reported where it is paid.
    .unwrap_or(true)
}

/// Whether `player` controls at least one creature eligible to be tapped for enlist.
fn has_enlist_candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> bool {
    s.battlefield().iter().any(|&slot| {
        can_enlist(s, player, attackers, slot) && leaves_attack_payable(s, t, attackers, slot)
    })
}

/// The `nth` enlist ability of `slot`, if it has one ([`vellum_card::Ability::enlist`]).
fn enlist_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    nth: u8,
) -> Option<(ObjectAbility, &'static Ability)> {
    s.abilities(t, slot)
        .filter(|(_, ability)| ability.is_enlist())
        .nth(usize::from(nth))
}

/// The next `(attacker, seen)` enlist choice in battlefield order, starting from `after` at
/// ability `from_seen` (or the first declared attacker when `after` is `None`), only when at
/// least one eligible creature can be tapped.
fn next_enlist<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    after: Option<L::Slot>,
    from_seen: u8,
) -> Option<(L::Slot, u8)> {
    let attackers = attacking(s);
    // The active players who have a creature to tap: each taps their own.
    let able = (s.active_players()).filter(|player| has_enlist_candidate(s, t, player, attackers));
    if able.is_empty() {
        return None;
    }
    let attackers = attackers.filter(|slot| able.contains(payer_of(s, slot)));
    let mut past = after.is_none();
    for &slot in s.battlefield() {
        if !past {
            if Some(slot) == after {
                past = true;
                if attackers.contains(slot) && enlist_ability(s, t, slot, from_seen).is_some() {
                    return Some((slot, from_seen));
                }
            }
            continue;
        }
        if attackers.contains(slot) && enlist_ability(s, t, slot, 0).is_some() {
            return Some((slot, 0));
        }
    }
    None
}

/// The exerted permanents whose exerter's untap step this is ([CR 701.43a]): "you choose to
/// have it not untap during your next untap step." This step ends the active player's
/// exertion of each one, whoever controls it, leaves any other player's, and returns those the active player controls that are tapped, which stay
/// tapped. A creature exerted by a player who controlled it only until end of turn untaps in
/// its owner's untap step as usual, and one that is already untapped just loses its mark.
/// Called only in a game with [`Capability::SkipsUntap`].
///
/// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
#[cold]
#[inline(never)]
pub(crate) fn skip_exerted_untaps<L: Layout>(s: &mut State<L>) -> Bitboard<L::Slot> {
    let exerted = s.marked(ObjectMarks::EXERTED);
    let mut skipped = Bitboard::EMPTY;
    if exerted.is_empty() {
        return skipped;
    }
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        i += 1;
        if !exerted.contains(slot) {
            continue;
        }
        let ended = s.exerters(slot).filter(|by| s.is_active(by));
        if ended.is_empty() {
            continue;
        }
        s.end_exertions(slot, ended);
        if s.is_active(s.controller(slot)) && s.object(slot).is_tapped() {
            skipped.insert(slot);
        }
    }
    skipped
}
