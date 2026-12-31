//! Phasing ([CR 702.26]): an effect that phases permanents out, and the untap step's phasing.
//!
//! The kernel's mutators ([`State::phase_out`], [`State::phase_in`]) do the work: a phased-out
//! permanent stays on the battlefield by its zone and leaves every battlefield list, so the rules
//! need nothing else to treat it as though it does not exist.
//!
//! [CR 702.26]: https://yawgatog.com/resources/magic-rules/#R70226
//!
//! "Until this leaves the battlefield" is the pair of effects that [`super::one_shot`] implements
//! for exile, with phasing in place of the zone change ([`until_this_leaves_instruction`]). "Until you
//! roll a 3 or less while rolling to visit your Attractions" waits for a roll instead
//! ([`until_visit_roll_instruction`]).
//!
//! Implements: CR 502.1, CR 610.4, CR 702.26

use vellum_card::{Effect, Filter, KeywordEffect, Keywords, Objects, RuleChange};

use crate::bitboard::Bitboard;
use crate::continuous::{self, layers, rule_change};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, MatchedEvent, Sink};
use crate::stack::trigger;
use crate::state::{Continuous, Duration, Link, Memo, RuleKind, State, Subject, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::phasing::PhasedOut;
use vellum_kernel::reference::Permanents;

/// [`Effect::PhaseOut`](vellum_card::Effect::PhaseOut): "[Permanents] phase out"
/// ([CR 702.26b]): "If a permanent phases out, its status changes to “phased out.” Except for
/// rules and effects that specifically mention phased-out permanents, a phased-out permanent is
/// treated as though it does not exist." The outcome is the permanents that phased out directly.
///
/// Who controls each is read through the layers, which an instruction before may have changed,
/// so they are brought up to date first: that player's untap step phases it in.
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    phase_out(run, permanents)
}

/// Those of `permanents` that no effect keeps from phasing out ([`vellum_card::Governed::CantPhaseOut`]),
/// as "until your next upkeep, this creature can't phase out" keeps one from doing so for any reason:
/// its own phasing, or an effect that would phase it out (see [CR 101.2]): "When a rule or effect
/// allows or directs something to happen, and another effect states that it can't happen, the “can't”
/// effect takes precedence."
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
fn free_to_phase_out<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanents: Permanents<L>,
) -> Permanents<L> {
    let bans = t.rules_of(RuleKind::CantPhaseOut);
    if bans.is_empty() {
        return permanents;
    }
    s.permanents_in(permanents.slots().filter(|slot| {
        let on_it = s.effect_rules_on(s.object_ref(slot));
        on_it.common(bans).is_empty()
    }))
}

/// Phases `permanents` out together, with what is attached to them, but for those that can't phase
/// out. The outcome is the permanents that phased out directly.
pub(crate) fn phase_out<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    let permanents = free_to_phase_out(game.state, game.table, permanents);
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // The instructions after this one may ask about the resolving ability's own source, or what it
    // triggered on, as it last was (see CR 608.2h). This also brings the layers up to date.
    run.remember(run.state().phasing_out_with(permanents))?;
    let game = run.game();
    send_out(game.state, game.table, permanents)?;
    // The next instruction may read the permanents that are left ("Those permanents phase
    // out. ... deals 5 damage to each creature").
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), permanents.slots()))
}

/// Triggers the abilities that hear `permanents` phase out, and phases them out with what is
/// attached to them. The layer results must be current. An ability that is waiting or on the stack
/// may still ask about one of them, so what it asks is kept as it phases out (see CR 608.2h).
fn send_out<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanents: Permanents<L>,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::PhasesIn) {
        let permanents = s.phasing_out_with(permanents);
        trigger::match_built(s, t, &MatchedEvent::PhasesOut { permanents })?;
    }
    trigger::keep_phasing(s, t, s.phasing_out_with(permanents))?;
    s.phase_out(t, permanents)
}

/// [`Effect::PhaseOutUntilThisLeaves`](vellum_card::Effect::PhaseOutUntilThisLeaves):
/// "[Permanents] phase out until this leaves the battlefield". No untap step phases them in while
/// they remember the source ([`Memo::PhasedOutUntil`]), and the move that takes the source off the
/// battlefield does ([`phase_in_released`]), unless they can't phase in then. If the source has left already, nothing phases out, as
/// nothing is exiled until then either (see CR 610.3b). A source that is itself phased out has
/// not left (see CR 702.26d). With `tapped`, "tap that creature as it phases in this way": each
/// remembers that too ([`Memo::PhasesInTapped`]), and [`State::phase_in`] taps it before anything
/// can see it, so no event says that it became tapped. The outcome is the permanents named, all phased out now.
#[cold]
#[inline(never)]
pub(crate) fn until_this_leaves_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    tapped: bool,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    if s.current(source).is_none() || s.object(source.slot).zone() != Zone::Battlefield {
        return Ok(Outcome::NOTHING);
    }
    let outcome = instruction(run, objects)?;
    for slot in outcome.objects.one_per_stack().sorted(|slot| slot) {
        let until = Memo::PhasedOutUntil(Link::to(source));
        run.game().state.remember(slot, until)?;
        if tapped {
            run.game().state.remember(slot, Memo::PhasesInTapped)?;
        }
    }
    Ok(outcome)
}

/// [`KeywordEffect::PhaseOutUntilVisitRoll`](vellum_card::KeywordEffect::PhaseOutUntilVisitRoll):
/// "[Permanents] phase out until you roll a 3 or less while rolling to visit your Attractions"
/// ([CR 610.4a]): "A permanent phased out this way doesn’t phase in as a result of the turn-based action
/// during a player’s untap step". Each remembers whose roll it waits for ([`Memo::PhasedOutUntilRoll`]),
/// which outlasts the source, and that the source phased it out ([`Memo::PhasedOutWith`]).
///
/// If that player has made such a roll since the ability triggered, nothing happens ([CR 610.4c]): "If a resolving triggered ability creates the initial one-shot effect that causes the
/// permanent to phase out, and the specified event has already occurred before that one-shot effect
/// would occur but after that ability triggered, the permanent doesn’t phase out."
///
/// [CR 610.4a]: https://yawgatog.com/resources/magic-rules/#R6104a
/// [CR 610.4c]: https://yawgatog.com/resources/magic-rules/#R6104c
#[cold]
#[inline(never)]
pub(crate) fn until_visit_roll_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    most: u8,
) -> Result<Outcome<L>, Full> {
    let entry = &run.resolution().entry;
    if entry.modes.until_happened() {
        return Ok(Outcome::NOTHING);
    }
    let (source, roller) = (entry.source(), entry.controller());
    let outcome = instruction(run, objects)?;
    let game = run.game();
    for slot in outcome.objects.one_per_stack().sorted(|slot| slot) {
        (game.state).remember(slot, Memo::PhasedOutUntilRoll(roller, most))?;
        if let Some(source) = source
            && game.table.can(Capability::ReadsPhasedOutWith)
        {
            game.state.note_phased_out_with(slot, source)?;
        }
    }
    Ok(outcome)
}

/// Phases in what waited for `player` to roll a number while rolling to visit their Attractions that
/// `result`, which they have just rolled, reaches ([CR 610.4]): "A second one-shot effect is created immediately after
/// the specified event." An ability on the stack that would phase something out until such a roll
/// notes that it has happened.
///
/// [CR 610.4]: https://yawgatog.com/resources/magic-rules/#R6104
#[cold]
#[inline(never)]
pub(crate) fn ended_by_visit_roll<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (player, result): (Seat, i64),
) -> Result<(), Full> {
    s.note_until_happened(&|entry| {
        entry.controller() == player
            && (entry.ability_in(t)).is_some_and(|ability| {
                ability.data_effects().any(|effect| {
                    effect.any(&|instruction| {
                        matches!(
                            instruction,
                            Effect::Keyword(KeywordEffect::PhaseOutUntilVisitRoll { most, .. })
                                if result <= i64::from(*most)
                        )
                    })
                })
            })
    });
    let waiting = s.phased_out_until_roll(player, result);
    if waiting.is_empty() {
        return Ok(());
    }
    phase_in_released(s, t, sink, waiting)
}

/// Phases in the permanents of `waiting`, which were phased out until something that has just
/// happened: a permanent left the battlefield, or a player rolled a number. The active player's creatures among them may attack this turn (see
/// CR 702.26d).
pub(crate) fn phase_in_released<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    waiting: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // One that can't phase in now waits for nothing any more, so an untap step phases it in
    // once it can.
    let held = held_out(s, t, sink)? & waiting;
    s.forget_phased_out_until(held);
    let phasing_in = s.phasing_in_among(waiting & !held);
    if phasing_in.is_empty() {
        return Ok(());
    }
    bring_in(s, t, sink, phasing_in)?;
    tell_phased_in(s, t, phasing_in)
}

/// [`KeywordEffect::PhaseIn`](vellum_card::KeywordEffect::PhaseIn): "That permanent phases in", said
/// by a delayed ability of the permanents it carries. It mentions them, so it finds them phased out
/// ([CR 702.26b]): "Except for rules and effects that specifically mention phased-out permanents, a
/// phased-out permanent is treated as though it does not exist." One that phased out attached to
/// another that is still phased out waits for it (see CR 702.26g), and one that an effect keeps from
/// phasing in stays out. The outcome is the permanents that phased in.
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
#[cold]
#[inline(never)]
pub(crate) fn phase_in_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Full> {
    let carried = run.scene().carried_phased_out();
    if carried.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let game = run.game();
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let held = held_out(s, t, sink)?;
    let direct = (carried & !held).filter(|slot| !s.phased_out_indirectly(slot));
    let phasing_in = s.phasing_in_among(direct);
    if phasing_in.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    bring_in(s, t, sink, phasing_in)?;
    tell_phased_in(s, t, phasing_in)?;
    Ok(Outcome::acted_on(run.state(), direct))
}

/// [`KeywordEffect::PhaseSwap`](vellum_card::KeywordEffect::PhaseSwap): "Simultaneously, all
/// phased-out creatures phase in and all creatures with phasing phase out", whoever controls them.
/// Both groups are settled before either changes, as in the untap step ([`phase_for_active`]). The
/// filter reads a phased-out permanent as the face it is printed with or copies, since no layer results
/// are kept for it: one that only an effect made a creature is none. One that phased out attached to
/// another that is phased out comes back only with that one (see CR 702.26g). The outcome is the permanents that phased directly.
#[cold]
#[inline(never)]
pub(crate) fn swap_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: &Filter,
) -> Result<Outcome<L>, Full> {
    let you = run.resolution().controller();
    let words = run.scene().words();
    let game = run.game();
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    layers::refresh(s, t, sink)?;
    let held = held_out(s, t, sink)?;
    let direct = (s.phased_out() & !held)
        .filter(|slot| !s.phased_out_indirectly(slot) && filter.matches(s, t, slot, you, &words));
    let phasing_in = s.phasing_in_among(direct);
    let phasing = s.in_zone(Zone::Battlefield).filter(|slot| {
        s.derived(slot).keywords.contains(Keywords::PHASING)
            && filter.matches(s, t, slot, you, &words)
    });
    let phasing_out = free_to_phase_out(s, t, s.permanents_in(phasing));
    let changed = direct | phasing_out.slots();
    if changed.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    if !phasing_out.is_empty() {
        send_out(s, t, phasing_out)?;
    }
    // "Tap that creature as it phases in this way" is said of its return as another permanent leaves.
    s.forget_phased_out_until(phasing_in.slots());
    bring_in(s, t, sink, phasing_in)?;
    tell_phased_in(s, t, phasing_in)?;
    Ok(Outcome::acted_on(run.state(), changed))
}

/// "[Permanents] can't phase in [duration]" ([`vellum_card::Governed::CantPhaseIn`]), as an effect
/// that resolves says of permanents it named, phased out by then or not. The outcome is those
/// permanents.
#[cold]
#[inline(never)]
pub(crate) fn cant_phase_in<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    objects: Objects,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    // Whether the duration begins is read through the layers, which the permanents that just
    // phased out changed. An effect whose duration doesn't begin never starts (see CR 611.2b).
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let named = run.scene().objects(objects);
    let s = run.state();
    let named = named & (s.in_zone(Zone::Battlefield) | s.phased_out());
    for slot in named.one_per_stack().sorted(|slot| slot) {
        let (game, resolution) = run.resolving();
        let subject = Subject::Object(game.state.object_ref(slot));
        continuous::start(game, resolution, Continuous::Rule(subject, id), duration)?;
    }
    Ok(Outcome::acted_on(run.state(), named))
}

/// The phased-out permanents that an effect keeps from phasing in: those that a resolved one named
/// ([`cant_phase_in`]), or all of them while a permanent says "Permanents can't phase in." Which
/// permanents have that ability is read through the layers, so they are brought up to date first.
fn held_out<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let locks = t.rules_of(RuleKind::CantPhaseIn);
    if locks.is_empty() {
        return Ok(Bitboard::EMPTY);
    }
    layers::refresh(s, t, sink)?;
    let s = &*s;
    if (rule_change::makers(s, t, RuleKind::CantPhaseIn).next()).is_some() {
        return Ok(s.phased_out());
    }
    Ok(s.phased_out().filter(|slot| {
        let on_it = s.effect_rules_on(s.object_ref(slot));
        !on_it.common(locks).is_empty()
    }))
}

/// The phasing of the untap step, before anything untaps ([CR 502.1]): "First, all phased-in
/// permanents with phasing that the active player controls phase out, and all phased-out
/// permanents that the active player controlled when they phased out phase in. This all happens
/// simultaneously." While nothing is phased out, one test of an empty set and one of whether a
/// permanent of the game can have phasing.
///
/// A permanent that phases in has been under its controller's control continuously since their
/// turn began, so it can attack and pay {T} costs this turn (see [CR 302.6]): "A creature's activated
/// ability with the tap symbol or the untap symbol in its activation cost can't be activated
/// unless the creature has been under its controller's control continuously since their most
/// recent turn began."
///
/// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
/// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
#[inline]
pub(crate) fn untap_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if s.phased_out().is_empty() && !t.can(Capability::Phasing) {
        return Ok(());
    }
    phase_for_active(s, t, sink)
}

/// The rare path of [`untap_step`], out of line. Both groups are chosen before either changes, so
/// nothing phases out and in again. Those that phase out go first, so that an Aura or Equipment
/// phasing in doesn't find what it was attached to on the battlefield as that phases out.
#[cold]
#[inline(never)]
fn phase_for_active<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let active = s.turn().active();
    let held = held_out(s, t, sink)? | s.phased_out_until_any();
    let phasing_in = s.phasing_in_but(active, held);
    let phasing_out = with_phasing(s, t, sink, active)?;
    if !phasing_out.is_empty() {
        send_out(s, t, phasing_out)?;
    }
    if phasing_in.is_empty() {
        if !phasing_out.is_empty() {
            layers::refresh(s, t, sink)?;
            crate::game::designations::check_permanents(s, t, sink)?;
        }
        return Ok(());
    }
    bring_in(s, t, sink, phasing_in)?;
    s.reset_permanents_for_turn(active);
    // The abilities wait until a player would receive priority, in the upkeep (see CR 502.4).
    tell_phased_in(s, t, phasing_in)
}

/// The phased-in permanents with phasing that `active` controls, or a player who takes their turn
/// with them (see [CR 702.26a]): "all phased-in
/// permanents with phasing that player controls “phase out.”" Printed or given, the keyword is
/// read through the layers, so they are brought up to date first.
///
/// [CR 702.26a]: https://yawgatog.com/resources/magic-rules/#R70226a
fn with_phasing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    active: Seat,
) -> Result<Permanents<L>, Full> {
    if !t.can(Capability::Phasing) {
        return Ok(s.permanents_in(Bitboard::EMPTY));
    }
    layers::refresh(s, t, sink)?;
    let phasing = s.in_zone(Zone::Battlefield).filter(|slot| {
        let derived = s.derived(slot);
        s.takes_turn_with(derived.controller, active)
            && derived.keywords.contains(Keywords::PHASING)
    });
    Ok(free_to_phase_out(s, t, s.permanents_in(phasing)))
}

/// Phases in `phasing_in` and brings what depends on them up to date.
fn bring_in<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    phasing_in: PhasedOut<L>,
) -> Result<(), Full> {
    s.phase_in(phasing_in)?;
    layers::refresh(s, t, sink)?;
    crate::game::designations::check_permanents(s, t, sink)?;
    if s.has_preparations() {
        let mut phased_in = s.permanents_in(phasing_in.slots());
        while let Some(permanent) = s.next_permanent(&mut phased_in) {
            let slot = permanent.slot();
            if s.is_prepared(slot) {
                s.create_prepare_copy(t, sink, slot)?;
            }
        }
    }
    Ok(())
}

/// Triggers the abilities that hear a permanent phase in, for each of `phased_in`.
fn tell_phased_in<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    phased_in: PhasedOut<L>,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::PhasesIn) {
        // All of them phased in at once, so each hears the others and itself.
        for slot in s.in_game_order(t, phased_in.slots())?.iter().copied() {
            let object = s.object_ref(slot);
            trigger::match_built(s, t, &MatchedEvent::PhasesIn { object })?;
        }
    }
    Ok(())
}
